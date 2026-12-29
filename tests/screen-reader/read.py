"""Reads and uses the to-do example through AT-SPI, as a screen reader on Linux does.
Started by run.sh, which gives it an accessibility bus of its own."""
import pyatspi, time, sys, subprocess, os, faulthandler, functools
print=functools.partial(print,flush=True)
faulthandler.dump_traceback_later(25,exit=True)
pyatspi.setTimeout(1500,3000)
app=subprocess.Popen([sys.argv[1]]); time.sleep(1.5)
def find():
    d=pyatspi.Registry.getDesktop(0)
    for a in d:
        try:
            if a and a.get_process_id()==app.pid: return a
        except Exception as e: print(e)
a=None
for _ in range(20):
    a=find()
    if a and a.childCount: break
    time.sleep(.3)
print('app',a, a and a.childCount)
nodes=[]
def dump(n,d=0):
    nodes.append(n)
    s=[str(x) for x in (pyatspi.STATE_FOCUSED,pyatspi.STATE_CHECKED,pyatspi.STATE_FOCUSABLE) if n.getState().contains(x)]
    t=''
    try: q=n.queryText(); t=f' text={q.getText(0,-1)!r} caret={q.caretOffset}'
    except NotImplementedError: pass
    try: e=n.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
    except NotImplementedError: e=pyatspi.Registry.getDesktop(0) and type('E',(),dict(x=0,y=0,width=0,height=0))
    print('  '*d+n.getRoleName(), repr(n.name), t, [x.split('_')[-1] for x in s], (e.x,e.y,e.width,e.height))
    for c in n: dump(c,d+1)
dump(a)
def by(name,role): return next(n for n in nodes if n.name==name and n.getRoleName()==role)
sh=lambda c: subprocess.run(c,shell=True,env={**os.environ,'LC_ALL':'C.UTF-8'})
w=subprocess.run(f'xdotool search --onlyvisible --pid {app.pid} | tail -1',shell=True,capture_output=True,text=True).stdout.strip()
events=[]
def on(e): events.append((str(e.type),getattr(e.source,'name',''),e.detail1,e.detail2,str(e.any_data)[:40]))
for t in ('object:text-changed','object:text-caret-moved','object:state-changed:focused','object:state-changed:checked','object:announcement','object:children-changed:add','object:property-change:accessible-name'): pyatspi.Registry.registerEventListener(on,t)
def pump(s=.6):
    end=time.time()+s
    from gi.repository import GLib
    c=GLib.MainContext.default()
    while time.time()<end:
        while c.pending(): c.iteration(False)
        time.sleep(.02)
sh(f'xdotool windowfocus --sync {w}'); pump()
sh("xdotool type --delay 60 'กี่ปู'"); pump()
sh("xdotool key Return"); pump()
sh("xdotool key Tab"); pump()
b=by('โทรหาแม่','check box'); print('click', b.queryAction().doAction(0)); pump()
f=by('รายการใหม่','entry' if any(n.getRoleName()=='entry' for n in nodes) else 'text')
print('set', f.queryEditableText().setTextContents('จากโปรแกรมอ่านหน้าจอ')); pump()
print(f.queryText().getText(0,-1))
for e in events: print(e)
said = [e[1] for e in events if e[0] == 'object:announcement']
assert 'เพิ่ม กี่ปู แล้ว' in said, 'the message was not announced'
assert any(e[0] == 'object:state-changed:checked' and e[1] == 'โทรหาแม่' for e in events), 'the box was not ticked'
assert f.queryText().getText(0,-1) == 'จากโปรแกรมอ่านหน้าจอ'
print('everything the screen reader needs is there')

app.kill()
