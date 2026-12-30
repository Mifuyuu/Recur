//! Collects CSS class names reachable from the app's root component so unused rules can be left out.
use crate::ui::{Body, Compiler, FnLike, Item};
use oxc_ast::ast::*;
use oxc_syntax::operator::BinaryOperator;
use std::collections::{HashMap, HashSet, VecDeque};

impl<'a> Compiler<'a> {
    /// Returns the set of CSS class names that reachable code may use, or `None` if a dynamic
    /// partial-token class construction forces keeping every class.
    pub(crate) fn collect_used_classes(&self, root: usize) -> Option<HashSet<String>> {
        let mut s = Scanner {
            c: self,
            visited: vec![false; self.globals.len()],
            queue: VecDeque::new(),
            used: HashSet::new(),
            strings: HashSet::new(),
            needs_strings: false,
            has_dynamic_class: false,
            has_dynamic_string: false,
        };
        s.enqueue(root);
        while let Some(g) = s.queue.pop_front() {
            let module = self.globals[g].module;
            match self.globals[g].item {
                Item::Func(f) => s.walk_fn(module, f),
                Item::Const(e, _) => {
                    let locals = HashMap::new();
                    s.walk_expr(module, &locals, e);
                }
                Item::Enum(en) => {
                    for m in &en.body.members {
                        if let Some(init) = &m.initializer {
                            let locals = HashMap::new();
                            s.walk_expr(module, &locals, init);
                        }
                    }
                }
                Item::Context(call) => {
                    let locals = HashMap::new();
                    for a in &call.arguments {
                        if let Some(ex) = a.as_expression() { s.walk_expr(module, &locals, ex); }
                    }
                }
                Item::Picture(_) | Item::Drawn(_) | Item::Command(_) => {}
            }
        }
        if s.has_dynamic_class {
            return None;
        }
        if s.needs_strings {
            if s.has_dynamic_string {
                return None;
            }
            s.used.extend(s.strings);
        }
        Some(s.used)
    }
}

struct Scanner<'a, 'b> {
    c: &'b Compiler<'a>,
    visited: Vec<bool>,
    queue: VecDeque<usize>,
    used: HashSet<String>,
    strings: HashSet<String>,
    needs_strings: bool,
    has_dynamic_class: bool,
    has_dynamic_string: bool,
}

fn add_tokens(text: &str, out: &mut HashSet<String>) {
    for tok in text.split_ascii_whitespace() {
        if !tok.is_empty() {
            out.insert(tok.to_string());
        }
    }
}

fn ends_mid_token(s: &str) -> bool {
    s.chars().last().is_some_and(|c| !c.is_ascii_whitespace())
}

fn starts_mid_token(s: &str) -> bool {
    s.chars().next().is_some_and(|c| !c.is_ascii_whitespace())
}

fn template_splits_token(t: &TemplateLiteral) -> bool {
    for (i, q) in t.quasis.iter().enumerate() {
        let txt = q.value.cooked.as_ref().and_then(|a| a.as_str()).unwrap_or(q.value.raw.as_str());
        if i > 0 && starts_mid_token(txt) {
            return true;
        }
        if i < t.expressions.len() && ends_mid_token(txt) {
            return true;
        }
    }
    false
}

impl<'a, 'b> Scanner<'a, 'b> {
    fn enqueue(&mut self, g: usize) {
        if !self.visited[g] {
            self.visited[g] = true;
            self.queue.push_back(g);
        }
    }

    fn note_ident(&mut self, module: usize, name: &str) {
        if let Some(&g) = self.c.modules[module].values.get(name) {
            self.enqueue(g);
        }
    }

    fn walk_fn(&mut self, module: usize, f: FnLike<'a>) {
        let mut locals = HashMap::new();
        for p in &f.params.items {
            self.walk_pat(module, &locals, &p.pattern);
        }
        match f.body {
            Body::Block(stmts) => self.walk_stmts(module, &mut locals, stmts),
            Body::Expr(e) => self.walk_expr(module, &locals, e),
        }
    }

    fn walk_stmts(&mut self, module: usize, locals: &mut HashMap<&'a str, &'a Expression<'a>>, stmts: &'a [Statement<'a>]) {
        for st in stmts {
            self.walk_stmt(module, locals, st);
        }
    }

    fn walk_stmt(&mut self, module: usize, locals: &mut HashMap<&'a str, &'a Expression<'a>>, st: &'a Statement<'a>) {
        match st {
            Statement::BlockStatement(b) => {
                let mut inner = locals.clone();
                self.walk_stmts(module, &mut inner, &b.body);
            }
            Statement::VariableDeclaration(v) => {
                for d in &v.declarations {
                    self.walk_pat(module, locals, &d.id);
                    if let Some(init) = &d.init {
                        self.walk_expr(module, locals, init);
                        if v.kind == VariableDeclarationKind::Const {
                            if let BindingPattern::BindingIdentifier(id) = &d.id {
                                locals.insert(id.name.as_str(), init);
                            }
                        }
                    }
                }
            }
            Statement::ExpressionStatement(e) => self.walk_expr(module, locals, &e.expression),
            Statement::ReturnStatement(r) => {
                if let Some(a) = &r.argument {
                    self.walk_expr(module, locals, a);
                }
            }
            Statement::IfStatement(i) => {
                self.walk_expr(module, locals, &i.test);
                self.walk_stmt(module, locals, &i.consequent);
                if let Some(alt) = &i.alternate {
                    self.walk_stmt(module, locals, alt);
                }
            }
            Statement::ForStatement(f) => {
                let mut inner = locals.clone();
                if let Some(init) = &f.init {
                    match init {
                        ForStatementInit::VariableDeclaration(v) => {
                            for d in &v.declarations {
                                self.walk_pat(module, &inner, &d.id);
                                if let Some(e) = &d.init {
                                    self.walk_expr(module, &inner, e);
                                }
                            }
                        }
                        _ => {
                            if let Some(e) = init.as_expression() {
                                self.walk_expr(module, &inner, e);
                            }
                        }
                    }
                }
                if let Some(t) = &f.test { self.walk_expr(module, &inner, t); }
                if let Some(u) = &f.update { self.walk_expr(module, &inner, u); }
                self.walk_stmt(module, &mut inner, &f.body);
            }
            Statement::ForOfStatement(f) => {
                let mut inner = locals.clone();
                self.walk_expr(module, &inner, &f.right);
                self.walk_stmt(module, &mut inner, &f.body);
            }
            Statement::ForInStatement(f) => {
                let mut inner = locals.clone();
                self.walk_expr(module, &inner, &f.right);
                self.walk_stmt(module, &mut inner, &f.body);
            }
            Statement::WhileStatement(w) => {
                self.walk_expr(module, locals, &w.test);
                self.walk_stmt(module, locals, &w.body);
            }
            Statement::DoWhileStatement(w) => {
                self.walk_stmt(module, locals, &w.body);
                self.walk_expr(module, locals, &w.test);
            }
            Statement::SwitchStatement(sw) => {
                self.walk_expr(module, locals, &sw.discriminant);
                for c in &sw.cases {
                    if let Some(t) = &c.test { self.walk_expr(module, locals, t); }
                    let mut inner = locals.clone();
                    self.walk_stmts(module, &mut inner, &c.consequent);
                }
            }
            Statement::TryStatement(t) => {
                let mut inner = locals.clone();
                self.walk_stmts(module, &mut inner, &t.block.body);
                if let Some(h) = &t.handler {
                    let mut h_inner = locals.clone();
                    self.walk_stmts(module, &mut h_inner, &h.body.body);
                }
                if let Some(f) = &t.finalizer {
                    let mut f_inner = locals.clone();
                    self.walk_stmts(module, &mut f_inner, &f.body);
                }
            }
            Statement::ThrowStatement(t) => self.walk_expr(module, locals, &t.argument),
            Statement::FunctionDeclaration(f) => {
                let mut inner = locals.clone();
                for p in &f.params.items {
                    self.walk_pat(module, &inner, &p.pattern);
                }
                if let Some(b) = &f.body {
                    self.walk_stmts(module, &mut inner, &b.statements);
                }
            }
            _ => {}
        }
    }

    fn walk_pat(&mut self, module: usize, locals: &HashMap<&'a str, &'a Expression<'a>>, pat: &'a BindingPattern<'a>) {
        match pat {
            BindingPattern::AssignmentPattern(a) => {
                self.walk_pat(module, locals, &a.left);
                self.walk_expr(module, locals, &a.right);
            }
            BindingPattern::ObjectPattern(o) => {
                for p in &o.properties {
                    self.walk_pat(module, locals, &p.value);
                }
            }
            BindingPattern::ArrayPattern(a) => {
                for e in a.elements.iter().flatten() {
                    self.walk_pat(module, locals, e);
                }
            }
            _ => {}
        }
    }

    fn walk_expr(&mut self, module: usize, locals: &HashMap<&'a str, &'a Expression<'a>>, e: &'a Expression<'a>) {
        match e.without_parentheses() {
            Expression::Identifier(id) => self.note_ident(module, id.name.as_str()),
            Expression::StringLiteral(s) => add_tokens(s.value.as_str().unwrap_or(""), &mut self.strings),
            Expression::TemplateLiteral(t) => {
                if template_splits_token(t) {
                    self.has_dynamic_string = true;
                }
                for q in &t.quasis {
                    let txt = q.value.cooked.as_ref().and_then(|a| a.as_str()).unwrap_or(q.value.raw.as_str());
                    add_tokens(txt, &mut self.strings);
                }
                for ex in &t.expressions {
                    self.walk_expr(module, locals, ex);
                }
            }
            Expression::ArrayExpression(a) => {
                for el in &a.elements {
                    match el {
                        ArrayExpressionElement::SpreadElement(sp) => self.walk_expr(module, locals, &sp.argument),
                        _ => {
                            if let Some(ex) = el.as_expression() {
                                self.walk_expr(module, locals, ex);
                            }
                        }
                    }
                }
            }
            Expression::ObjectExpression(o) => {
                for prop in &o.properties {
                    match prop {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            if p.computed {
                                if let Some(k) = p.key.as_expression() { self.walk_expr(module, locals, k); }
                            }
                            self.walk_expr(module, locals, &p.value);
                        }
                        ObjectPropertyKind::SpreadProperty(sp) => self.walk_expr(module, locals, &sp.argument),
                    }
                }
            }
            Expression::CallExpression(c) => {
                self.walk_expr(module, locals, &c.callee);
                for a in &c.arguments {
                    match a {
                        Argument::SpreadElement(sp) => self.walk_expr(module, locals, &sp.argument),
                        _ => {
                            if let Some(ex) = a.as_expression() { self.walk_expr(module, locals, ex); }
                        }
                    }
                }
            }
            Expression::NewExpression(c) => {
                self.walk_expr(module, locals, &c.callee);
                for a in &c.arguments {
                    if let Some(ex) = a.as_expression() { self.walk_expr(module, locals, ex); }
                }
            }
            Expression::StaticMemberExpression(m) => self.walk_expr(module, locals, &m.object),
            Expression::ComputedMemberExpression(m) => {
                self.walk_expr(module, locals, &m.object);
                self.walk_expr(module, locals, &m.expression);
            }
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::CallExpression(call) => {
                    self.walk_expr(module, locals, &call.callee);
                    for a in &call.arguments {
                        if let Some(ex) = a.as_expression() { self.walk_expr(module, locals, ex); }
                    }
                }
                ChainElement::StaticMemberExpression(m) => self.walk_expr(module, locals, &m.object),
                ChainElement::ComputedMemberExpression(m) => {
                    self.walk_expr(module, locals, &m.object);
                    self.walk_expr(module, locals, &m.expression);
                }
                _ => {}
            },
            Expression::ConditionalExpression(c) => {
                self.walk_expr(module, locals, &c.test);
                self.walk_expr(module, locals, &c.consequent);
                self.walk_expr(module, locals, &c.alternate);
            }
            Expression::LogicalExpression(l) => {
                self.walk_expr(module, locals, &l.left);
                self.walk_expr(module, locals, &l.right);
            }
            Expression::BinaryExpression(b) => {
                if b.operator == BinaryOperator::Addition {
                    if let Expression::StringLiteral(s) = b.left.without_parentheses() {
                        if ends_mid_token(s.value.as_str().unwrap_or("")) {
                            self.has_dynamic_string = true;
                        }
                    }
                    if let Expression::StringLiteral(s) = b.right.without_parentheses() {
                        if starts_mid_token(s.value.as_str().unwrap_or("")) {
                            self.has_dynamic_string = true;
                        }
                    }
                }
                self.walk_expr(module, locals, &b.left);
                self.walk_expr(module, locals, &b.right);
            }
            Expression::UnaryExpression(u) => self.walk_expr(module, locals, &u.argument),
            Expression::AssignmentExpression(a) => self.walk_expr(module, locals, &a.right),
            Expression::AwaitExpression(a) => self.walk_expr(module, locals, &a.argument),
            Expression::ArrowFunctionExpression(f) => {
                let mut inner = locals.clone();
                for p in &f.params.items {
                    self.walk_pat(module, &inner, &p.pattern);
                }
                match &f.body {
                    ArrowFunctionBody::FunctionBody(b) => self.walk_stmts(module, &mut inner, &b.statements),
                    b => self.walk_expr(module, &inner, b.to_expression()),
                }
            }
            Expression::FunctionExpression(f) => {
                let mut inner = locals.clone();
                for p in &f.params.items {
                    self.walk_pat(module, &inner, &p.pattern);
                }
                if let Some(b) = &f.body {
                    self.walk_stmts(module, &mut inner, &b.statements);
                }
            }
            Expression::TSAsExpression(x) => self.walk_expr(module, locals, &x.expression),
            Expression::TSSatisfiesExpression(x) => self.walk_expr(module, locals, &x.expression),
            Expression::TSNonNullExpression(x) => self.walk_expr(module, locals, &x.expression),
            Expression::JSXElement(el) => self.walk_jsx_element(module, locals, el),
            Expression::JSXFragment(fr) => {
                for ch in &fr.children {
                    self.walk_jsx_child(module, locals, ch);
                }
            }
            _ => {}
        }
    }

    fn walk_jsx_element(&mut self, module: usize, locals: &HashMap<&'a str, &'a Expression<'a>>, el: &'a JSXElement<'a>) {
        match &el.opening_element.name {
            JSXElementName::Identifier(id) => self.note_ident(module, id.name.as_str()),
            JSXElementName::IdentifierReference(id) => self.note_ident(module, id.name.as_str()),
            JSXElementName::MemberExpression(m) => {
                let mut cur = &m.object;
                loop {
                    match cur {
                        JSXMemberExpressionObject::IdentifierReference(id) => { self.note_ident(module, id.name.as_str()); break; }
                        JSXMemberExpressionObject::MemberExpression(inner) => cur = &inner.object,
                        JSXMemberExpressionObject::ThisExpression(_) => break,
                    }
                }
            }
            _ => {}
        }
        for attr in &el.opening_element.attributes {
            match attr {
                JSXAttributeItem::Attribute(a) => {
                    let is_class = matches!(&a.name, JSXAttributeName::Identifier(id) if id.name == "className");
                    match &a.value {
                        Some(JSXAttributeValue::StringLiteral(s)) => {
                            let txt = s.value.as_str().unwrap_or("");
                            add_tokens(txt, &mut self.strings);
                            if is_class {
                                add_tokens(txt, &mut self.used);
                            }
                        }
                        Some(JSXAttributeValue::ExpressionContainer(c)) => {
                            if let Some(ex) = c.expression.as_expression() {
                                if is_class {
                                    self.collect_class_expr(module, locals, ex, 0);
                                }
                                self.walk_expr(module, locals, ex);
                            }
                        }
                        Some(JSXAttributeValue::Element(inner)) => self.walk_jsx_element(module, locals, inner),
                        Some(JSXAttributeValue::Fragment(fr)) => {
                            for ch in &fr.children { self.walk_jsx_child(module, locals, ch); }
                        }
                        None => {}
                    }
                }
                JSXAttributeItem::SpreadAttribute(sp) => {
                    self.needs_strings = true;
                    self.walk_expr(module, locals, &sp.argument);
                }
            }
        }
        for ch in &el.children {
            self.walk_jsx_child(module, locals, ch);
        }
    }

    fn walk_jsx_child(&mut self, module: usize, locals: &HashMap<&'a str, &'a Expression<'a>>, ch: &'a JSXChild<'a>) {
        match ch {
            JSXChild::Element(el) => self.walk_jsx_element(module, locals, el),
            JSXChild::Fragment(fr) => {
                for c in &fr.children { self.walk_jsx_child(module, locals, c); }
            }
            JSXChild::ExpressionContainer(c) => {
                if let Some(ex) = c.expression.as_expression() {
                    self.walk_expr(module, locals, ex);
                }
            }
            _ => {}
        }
    }

    /// Extracts statically known class tokens from a `className={...}` expression.
    fn collect_class_expr(&mut self, module: usize, locals: &HashMap<&'a str, &'a Expression<'a>>, e: &'a Expression<'a>, depth: usize) {
        if depth > 12 {
            self.needs_strings = true;
            return;
        }
        match e.without_parentheses() {
            Expression::StringLiteral(s) => add_tokens(s.value.as_str().unwrap_or(""), &mut self.used),
            Expression::TemplateLiteral(t) => {
                if template_splits_token(t) {
                    self.has_dynamic_class = true;
                    return;
                }
                for q in &t.quasis {
                    let txt = q.value.cooked.as_ref().and_then(|a| a.as_str()).unwrap_or(q.value.raw.as_str());
                    add_tokens(txt, &mut self.used);
                }
                for ex in &t.expressions {
                    self.collect_class_expr(module, locals, ex, depth + 1);
                }
            }
            Expression::ConditionalExpression(c) => {
                self.collect_class_expr(module, locals, &c.consequent, depth + 1);
                self.collect_class_expr(module, locals, &c.alternate, depth + 1);
            }
            Expression::LogicalExpression(l) => match l.operator {
                oxc_syntax::operator::LogicalOperator::And => {
                    self.collect_class_expr(module, locals, &l.right, depth + 1);
                }
                _ => {
                    self.collect_class_expr(module, locals, &l.left, depth + 1);
                    self.collect_class_expr(module, locals, &l.right, depth + 1);
                }
            },
            Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
                if let Expression::StringLiteral(s) = b.left.without_parentheses() {
                    if ends_mid_token(s.value.as_str().unwrap_or("")) {
                        self.has_dynamic_class = true;
                        return;
                    }
                }
                if let Expression::StringLiteral(s) = b.right.without_parentheses() {
                    if starts_mid_token(s.value.as_str().unwrap_or("")) {
                        self.has_dynamic_class = true;
                        return;
                    }
                }
                self.collect_class_expr(module, locals, &b.left, depth + 1);
                self.collect_class_expr(module, locals, &b.right, depth + 1);
            }
            Expression::CallExpression(c) => {
                // Handle `[a, b].join(" ")` and `[a, b].filter(Boolean).join(" ")`.
                if let Expression::StaticMemberExpression(m) = c.callee.without_parentheses() {
                    if m.property.name == "join" {
                        let space_sep = c.arguments.first().and_then(|a| a.as_expression()).is_some_and(|a| {
                            matches!(a.without_parentheses(), Expression::StringLiteral(s) if s.value.as_str().is_some_and(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_whitespace())))
                        });
                        if space_sep {
                            let arr_expr = match m.object.without_parentheses() {
                                Expression::CallExpression(inner) => match inner.callee.without_parentheses() {
                                    Expression::StaticMemberExpression(im) if im.property.name == "filter" => im.object.without_parentheses(),
                                    _ => m.object.without_parentheses(),
                                },
                                other => other,
                            };
                            if let Expression::ArrayExpression(arr) = arr_expr {
                                for el in &arr.elements {
                                    if let Some(ex) = el.as_expression() {
                                        self.collect_class_expr(module, locals, ex, depth + 1);
                                    } else {
                                        self.needs_strings = true;
                                    }
                                }
                                return;
                            }
                        }
                    }
                }
                self.needs_strings = true;
            }
            Expression::Identifier(id) => {
                let name = id.name.as_str();
                if name == "undefined" {
                    return;
                }
                if let Some(&init) = locals.get(name) {
                    self.collect_class_expr(module, locals, init, depth + 1);
                    return;
                }
                if let Some(&g) = self.c.modules[module].values.get(name) {
                    if let Item::Const(init, _) = self.c.globals[g].item {
                        let gm = self.c.globals[g].module;
                        let empty = HashMap::new();
                        self.collect_class_expr(gm, &empty, init, depth + 1);
                        return;
                    }
                }
                self.needs_strings = true;
            }
            Expression::BooleanLiteral(_) | Expression::NullLiteral(_) | Expression::NumericLiteral(_) => {}
            Expression::TSAsExpression(x) => self.collect_class_expr(module, locals, &x.expression, depth + 1),
            Expression::TSSatisfiesExpression(x) => self.collect_class_expr(module, locals, &x.expression, depth + 1),
            Expression::TSNonNullExpression(x) => self.collect_class_expr(module, locals, &x.expression, depth + 1),
            _ => self.needs_strings = true,
        }
    }
}
