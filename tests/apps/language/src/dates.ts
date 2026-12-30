// The same in every time zone, because the tests run in many.
type Visit = { who: string; at: Date; until: Date | null };

const pad = (n: number, size: number) => String(n).padStart(size, "0");
const show = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1, 2)}-${pad(d.getDate(), 2)} ${pad(d.getHours(), 2)}:${pad(d.getMinutes(), 2)}:${pad(d.getSeconds(), 2)}.${pad(d.getMilliseconds(), 3)} ${d.getDay()}`;
const utc = (d: Date) => [d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate(), d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds(), d.getUTCMilliseconds(), d.getUTCDay()].join();
const valid = (d: Date) => !Number.isNaN(d.getTime());

function daysOf(year: number, month: number): number {
  return new Date(year, month + 1, 0).getDate();
}
function moved(d: Date, days: number): Date {
  const next = new Date(d);
  next.setDate(next.getDate() + days);
  return next;
}
function setters(): string {
  const d = new Date(2024, 0, 31, 12, 30, 15, 250);
  const same = d;
  const out: string[] = [];
  let all = "";
  const one = d.setMonth(1);
  all += show(d) + "|";
  d.setFullYear(2023, 11, 31);
  all += show(d) + "|";
  d.setHours(36, 61, -1, 5);
  all += show(d) + "|";
  d.setMinutes(90);
  d.setSeconds(5, 7);
  d.setMilliseconds(1.9);
  all += show(d) + "|";
  d.setDate(-3);
  return [...out, all, show(same), String(one === new Date(2024, 1, 31, 12, 30, 15, 250).getTime())].join(" ");
}
function wrong(text: string): string {
  const d = new Date(text);
  const all = `${d.getTime()} ${d.getFullYear()} ${d.getDay()} ${d.getTimezoneOffset()} ${d.setHours(3)} ${d < new Date(0)} ${d >= new Date(0)}`;
  d.setFullYear(2020);
  return `${all} ${d.getFullYear()} ${valid(new Date(8.64e15))} ${valid(new Date(8.64e15 + 1))} ${valid(new Date(2020, 0 / 0))}`;
}

export function dates(): string[] {
  const visits: Visit[] = [
    { who: "b", at: new Date(2026, 11, 31, 9), until: null },
    { who: "a", at: new Date(2026, 0, 5, 18, 30), until: new Date(2026, 0, 5, 19) },
  ];
  const texts = ["2024-01-05", "2024-02", "2024", "2024-02-30", "2024-01-05T10:00Z", "2024-01-05T10:00:30.1239Z", "2024-01-05T10:00:30.5+07:00", "2024-01-05T24:00Z", "2024-01-05T23:59-0130", "+012024-06-01", "-000001-01-01T00:00Z", "1969-12-31T23:59:59.999Z"];
  const bad = ["", "x", "2024-13-01", "2024-01-32", "2024-01-05T25:00", "2024-01-05T10", "2024-01-05T24:01Z", "2024-01-05T10:60Z", "2024-01-05T10:00:00.Z", "2024-01-05T10:00+7", "20240105T10"];
  const local = ["2024-01-05T10:00", "2024-01-05 10:00:07", "2024-12-31T24:00"];
  return [
    show(new Date(2026, 11, 31)) + "|" + show(new Date(2026, 12, 1, 12)) + "|" + show(new Date(2024, -1, 0, 12)) + "|" + show(new Date(99, 1)) + "|" + show(new Date(100, 1, 1, 12)) + "|" + show(new Date(2026.9, 1.9, 1.9, 12.9)),
    [2023, 2024, 1900, 2000].map((y) => daysOf(y, 1)).join() + " " + Array.from({ length: 12 }, (_, m) => daysOf(2026, m)).join(),
    show(moved(new Date(2024, 1, 28, 12), 2)) + "|" + show(moved(new Date(2024, 0, 1, 12), -1)),
    setters(),
    wrong("not a date"),
    texts.map((t) => new Date(t).toISOString()).join(" "),
    bad.map((t) => String(valid(new Date(t)))).join(),
    local.map((t) => show(new Date(t))).join("|"),
    [0, 1e12, -1, 1.9, -62198755200000, 253402300800000, 8.64e15, -8.64e15].map((n) => utc(new Date(n)) + " " + new Date(n).toISOString()).join("|"),
    visits.toSorted((a, b) => a.at.getTime() - b.at.getTime()).map((v) => `${v.who} ${show(v.at)} ${v.until?.getHours() ?? "-"} ${v.until ? show(v.until) : ""}`).join("|"),
    `${visits[0]!.at > visits[1]!.at} ${visits[0]!.at <= visits[1]!.at} ${new Date(5) >= new Date(5)} ${new Date(5).valueOf()} ${new Date(new Date(7)).setTime(9.7)}`,
    `${Math.abs(new Date().getTime() - Date.now()) < 1000} ${new Date(2026, 5, 1).getTimezoneOffset() === (new Date(2026, 5, 1).getTime() - new Date("2026-06-01").getTime()) / 60000}`,
  ];
}
