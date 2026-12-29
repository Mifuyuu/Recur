export type Person = {
  id: number;
  name: string;
  city: string;
  star: boolean;
};

const FIRST = ["สมชาย", "มาลี", "ประเสริฐ", "กิตติ", "วันเพ็ญ", "ธนา", "ปรียา", "ณัฐ", "อรุณี", "ชัยวัฒน์", "ศิริพร"];
const LAST = ["ใจดี", "ทองคำ", "รักไทย", "แสงจันทร์", "ศรีสุข", "บุญมา", "พูนผล"];
const CITY = ["กรุงเทพฯ", "เชียงใหม่", "ขอนแก่น", "ภูเก็ต", "สงขลา"];

const pick = (list: string[], n: number) => list.slice(n % list.length, (n % list.length) + 1).join("");

export function makePeople(count: number): Person[] {
  return Array.from({ length: count }, (_, i) => ({
    id: i + 1,
    name: `${pick(FIRST, i)} ${pick(LAST, i)}`,
    city: pick(CITY, i),
    star: false,
  }));
}
