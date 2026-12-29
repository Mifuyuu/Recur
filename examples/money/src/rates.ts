// อัตราแลกเปลี่ยนจาก Frankfurter (https://frankfurter.dev) ใช้ได้โดยไม่ต้องสมัคร
export const ADDRESS = "https://api.frankfurter.dev/v2/rates";
export const FILE = "rates.json";

// หนึ่งแถวที่เซิร์ฟเวอร์ส่งมา: 1 base แลกได้ rate quote
export type Rate = { date: string; base: string; quote: string; rate: number };
export type Saved = { rates: Rate[]; at: number };

export const NAMES: { code: string; name: string }[] = [
  { code: "THB", name: "บาทไทย" },
  { code: "USD", name: "ดอลลาร์สหรัฐ" },
  { code: "EUR", name: "ยูโร" },
  { code: "JPY", name: "เยนญี่ปุ่น" },
  { code: "GBP", name: "ปอนด์อังกฤษ" },
  { code: "CNY", name: "หยวนจีน" },
  { code: "KRW", name: "วอนเกาหลีใต้" },
  { code: "SGD", name: "ดอลลาร์สิงคโปร์" },
  { code: "HKD", name: "ดอลลาร์ฮ่องกง" },
  { code: "MYR", name: "ริงกิตมาเลเซีย" },
  { code: "AUD", name: "ดอลลาร์ออสเตรเลีย" },
  { code: "CHF", name: "ฟรังก์สวิส" },
  { code: "INR", name: "รูปีอินเดีย" },
];

export function nameOf(code: string): string {
  return NAMES.reduce((found, n) => (n.code === code ? n.name : found), "");
}

// 1 ยูโรแลกสกุลนี้ได้เท่าไร และ 0 ถ้าไม่มีข้อมูล
export function perEuro(rates: Rate[], code: string): number {
  if (code === "EUR") return 1;
  return rates.reduce((found, r) => (r.base === "EUR" && r.quote === code ? r.rate : found), 0);
}

export function dayOf(rates: Rate[], code: string): string {
  return rates.reduce((found, r) => (r.quote === code ? r.date : found), "");
}

function whole(n: number): string {
  if (n < 1000) return `${n}`;
  const rest = n % 1000;
  return `${whole(Math.floor(n / 1000))},${rest < 10 ? "00" : rest < 100 ? "0" : ""}${rest}`;
}

// 1234.5 เป็น "1,234.50" ส่วนจำนวนที่เล็กมากได้ทศนิยมเพิ่ม
export function money(n: number): string {
  if (isNaN(n) || n >= 1e15) return "-";
  if (n > 0 && n < 0.1) return n.toFixed(6);
  const cents = Math.round(n * 100);
  const rest = cents % 100;
  return `${whole(Math.floor(cents / 100))}.${rest < 10 ? "0" : ""}${rest}`;
}
