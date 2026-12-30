/** Where search engines should send people, also when a copy of the site is served from somewhere else. */
export const site = "https://mifuyuu.github.io/Recur/";

/** What search engines and link previews read about one page. `path` is the same in both languages. */
export function tags(path: string, thai: boolean, title: string, description: string): [string, Record<string, string>][] {
  const [en, th] = [site + path, `${site}th/${path}`];
  const property = (property: string, content: string): [string, Record<string, string>] => ["meta", { property, content }];
  return [
    ["link", { rel: "canonical", href: thai ? th : en }],
    ["link", { rel: "alternate", hreflang: "en", href: en }],
    ["link", { rel: "alternate", hreflang: "th", href: th }],
    ["link", { rel: "alternate", hreflang: "x-default", href: en }],
    property("og:type", "website"),
    property("og:site_name", "Recur"),
    property("og:locale", thai ? "th_TH" : "en_US"),
    property("og:url", thai ? th : en),
    property("og:title", title),
    property("og:description", description),
    property("og:image", `${site}social.png`),
    property("og:image:width", "1200"),
    property("og:image:height", "630"),
    property("og:image:alt", "Recur: write it like React, ship it without a browser"),
    ["meta", { name: "twitter:card", content: "summary_large_image" }],
  ];
}
