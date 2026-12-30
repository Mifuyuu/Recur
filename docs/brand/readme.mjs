// Draws the two pictures of the README, in English and Thai: node docs/brand/readme.mjs
import { writeFileSync } from "node:fs";

const FONT = "Segoe UI, Leelawadee UI, Noto Sans Thai, Noto Sans, system-ui, sans-serif";
const LEG = "M0 0H64A33 33 0 0 1 77.74 63L100 100H64L28 40H0Z";
const ECHO = "M24.03 47L55.83 100H37.83L6.03 47ZM0 50.56L29.66 100H20.66L0 65.56Z";

const picture = (w, h, label, style, body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" role="img" aria-label="${label}" font-family="${FONT}">
<style>${style}@media (prefers-reduced-motion:reduce){*{animation:none!important}}</style>
<rect width="${w}" height="${h}" rx="18" fill="#0a1022"/>
${body}
</svg>
`;
const text = (x, y, size, fill, words, more = "") => `<text x="${x}" y="${y}" font-size="${size}" fill="${fill}" ${more}>${words}</text>`;

// Recur v0.4 and Tauri, the same numbers as the table in the README.
const METRICS = [
  ["Memory when idle", "แรมตอนเปิดทิ้งไว้", "MB", [[3.1, 71.2], [7.6, 94.4], [4.9, 72.6]]],
  ["Memory after use", "แรมหลังใช้งาน", "MB", [[3.2, 75.7], [8.6, 122.5], [5.3, 90.1]]],
  ["Time to first picture", "เวลาจนเห็นภาพแรก", "ms", [[115, 666], [197, 681], [134, 680]]],
  ["CPU time during use", "เวลา CPU ตอนใช้งาน", "ms", [[328, 1359], [1000, 1328], [1469, 2641]]],
  ["Click to screen change", "กดแล้วจอเปลี่ยน", "ms", [[28, 33], [29, 34], null]],
];
const APPS = [["Counter", "ตัวนับเลข"], ["1,000 rows", "1,000 แถว"], ["Task board", "กระดานงาน"]];

function performance(th) {
  const t = (en, thai) => (th ? thai : en);
  const [left, wide, longest, top, high] = [226, 242, 142, 104, 92];
  let b = `<rect x="32" y="30" width="12" height="12" rx="3" fill="#4d79ff"/>${text(52, 41, 15, "#f2f5ff", "Recur")}<rect x="108" y="30" width="12" height="12" rx="3" fill="#8b8f99"/>${text(128, 41, 15, "#f2f5ff", "Tauri")}`;
  b += text(928, 41, 14, "#9aa8cc", t("Shorter is better", "แท่งสั้นกว่าดีกว่า"), 'text-anchor="end"');
  APPS.forEach((a, i) => (b += text(left + i * wide, 84, 16, "#f2f5ff", t(...a), 'font-weight="600"')));
  METRICS.forEach(([en, thai, unit, of], m) => {
    const y = top + m * high;
    const most = Math.max(...of.flatMap((p) => p ?? []));
    b += `<path d="M32 ${y}H928" stroke="#2a3560"/>${text(32, y + 34, 15, "#f2f5ff", t(en, thai))}`;
    of.forEach((pair, i) => {
      const x = left + i * wide;
      if (!pair) return (b += text(x, y + 34, 14, "#9aa8cc", t("Not measured", "ไม่ได้วัด")));
      const times = pair[1] / pair[0];
      b += text(x, y + 28, 15, "#9db5ff", times < 1.25 ? t("About even", "พอ ๆ กัน") : `${times < 10 ? times.toFixed(1) : Math.round(times)}× ${t("less", "น้อยกว่า")}`, 'font-weight="600"');
      pair.forEach((v, k) => {
        const [w, at] = [Math.max(3, (v / most) * longest), y + 40 + k * 20];
        const r = Math.min(4, w / 2);
        b += `<path class="bar" style="animation-delay:${m * 90 + k * 60}ms" d="M${x} ${at}h${(w - r).toFixed(1)}a${r} ${r} 0 0 1 ${r} ${r}v${14 - 2 * r}a${r} ${r} 0 0 1 -${r} ${r}H${x}z" fill="${k ? "#8b8f99" : "#4d79ff"}"/>`;
        b += text((x + w + 8).toFixed(1), at + 12, 13, k ? "#9aa8cc" : "#f2f5ff", `${v.toLocaleString("en")} ${unit}`);
      });
    });
  });
  const end = top + METRICS.length * high;
  b += `<path d="M32 ${end}H928" stroke="#2a3560"/>` + text(32, end + 30, 13, "#9aa8cc", t("Recur v0.4 and Tauri from the same source files, on one Windows 11 computer, median of 3 rounds.", "Recur v0.4 กับ Tauri จากซอร์สชุดเดียวกัน บนเครื่อง Windows 11 หนึ่งเครื่อง ค่ากลางจาก 3 รอบ"));
  const label = METRICS.map(([en, thai, unit, of]) => `${t(en, thai)}: ${of.map((p, i) => `${t(...APPS[i])} ${p ? `Recur ${p[0]}, Tauri ${p[1]} ${unit}` : t("not measured", "ไม่ได้วัด")}`).join("; ")}`).join(". ");
  return picture(960, end + 50, label, ".bar{transform-box:fill-box;transform-origin:0 0;animation:grow .9s cubic-bezier(.2,.8,.2,1) backwards}@keyframes grow{from{transform:scaleX(0)}}", b);
}

// How high a platform stands says how sure it is. 0 is not there yet.
const PLATFORMS = [
  ["Windows 11 24H2", "Windows 11 24H2", 34, "Tested on a real computer", "ทดสอบบนเครื่องจริง", "win"],
  ["Windows 10, other 11", "Windows 10 และ 11 รุ่นอื่น", 10, "Expected to work, not tested", "น่าจะใช้ได้ ยังไม่ได้ทดสอบ", "win"],
  ["Ubuntu 24.04", "Ubuntu 24.04", 34, "Tested on a virtual display", "ทดสอบบนจอจำลอง", "linux"],
  ["Other Linux", "Linux อื่น ๆ", 10, "Expected to work, not tested", "น่าจะใช้ได้ ยังไม่ได้ทดสอบ", "linux"],
  ["macOS", "macOS", 0, "Not supported yet", "ยังไม่รองรับ", ""],
];
const flat = (x, y, inner) => `<g transform="translate(${x} ${y}) matrix(.866 -.5 .866 .5 0 0)">${inner}</g>`;
const square = (s, more) => `<rect x="${-s / 2}" y="${-s / 2}" width="${s}" height="${s}" rx="${s * 0.14}" ${more}/>`;
/** Stands on `y`. The same square again and again makes the side. */
const slab = (x, y, s, high, edge) => Array.from({ length: high }, (_, i) => flat(x, y - i, square(s, 'fill="url(#side)"'))).join("") + flat(x, y - high, square(s, `fill="#0d1530" stroke="${edge}" stroke-width="1.5"`));
// Turned to whoever looks at them, like the logo.
const MARKS = {
  win: '<path d="M-17-12h34v24h-34zM-17-4.500h34" fill="none" stroke="#9db5ff" stroke-width="2.4"/>',
  linux: '<path d="M-15-9l9 9-9 9M0 10h15" fill="none" stroke="#9db5ff" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>',
};

function platforms(th) {
  const t = (en, thai) => (th ? thai : en);
  const [cx, cy, floor] = [480, 158, 330];
  const at = (i) => 112 + i * 184;
  let b = `<defs><linearGradient id="side" x1="0" x2="1"><stop offset="0" stop-color="#4d79ff"/><stop offset="1" stop-color="#16339c"/></linearGradient><radialGradient id="glow"><stop offset="0" stop-color="#3f6dff" stop-opacity=".6"/><stop offset="1" stop-color="#3f6dff" stop-opacity="0"/></radialGradient></defs>`;
  b += `<ellipse cx="${cx}" cy="${cy}" rx="330" ry="130" fill="url(#glow)"/>`;
  PLATFORMS.forEach(([, , high], i) => {
    const way = `M${cx} ${cy}V236H${at(i)}V${floor}`.replace(`H${cx}`, "");
    b += `<path d="${way}" fill="none" stroke="#5d82f5" stroke-width="1.5" opacity="${high ? 0.55 : 0.4}" ${high ? "" : 'stroke-dasharray="4 6"'}/>`;
    if (high > 20) b += `<path class="pulse" style="animation-delay:${i * -0.7}s" d="${way}" pathLength="100" fill="none" stroke="#dbe4ff" stroke-width="2.5" stroke-linecap="round"/>`;
  });
  b += slab(cx, cy, 128, 30, "#7d9dff") + `<g transform="translate(${cx} ${cy - 30}) scale(.8 .46) translate(-50 -50)"><path d="${LEG}" fill="#fff"/><path d="${ECHO}" fill="#4d79ff"/></g>`;
  PLATFORMS.forEach(([en, thai, high, now, nowThai, mark], i) => {
    const x = at(i);
    b += high ? slab(x, floor, 84, high, high > 20 ? "#7d9dff" : "#4a63b8") + `<g transform="translate(${x} ${floor - high}) scale(1 .64)">${MARKS[mark]}</g>` : flat(x, floor, square(84, 'fill="#0a1022" stroke="#6478ba" stroke-width="1.5" stroke-dasharray="5 5"'));
    b += text(x, floor + 74, 15, "#f2f5ff", t(en, thai), 'text-anchor="middle" font-weight="600"') + text(x, floor + 96, 12.5, high > 20 ? "#9db5ff" : "#9aa8cc", t(now, nowThai), 'text-anchor="middle"');
  });
  return picture(960, floor + 124, PLATFORMS.map((p) => `${t(p[0], p[1])}: ${t(p[3], p[4])}`).join(". "), ".pulse{stroke-dasharray:7 93;animation:run 3.2s linear infinite}@keyframes run{from{stroke-dashoffset:100}to{stroke-dashoffset:0}}@media (prefers-reduced-motion:reduce){.pulse{display:none}}", b);
}

for (const [name, draw] of Object.entries({ performance, platforms })) {
  for (const th of [false, true]) writeFileSync(new URL(`${name}${th ? ".th" : ""}.svg`, import.meta.url), draw(th));
}
