/** Made up, so that the example works without a network. */

export type Sky = "sun" | "rain" | "night";
export type Hour = { time: string; sky: Sky; degrees: number };
export type Day = { name: string; sky: Sky; low: number; high: number; from: number; long: number };
export type City = { name: string; sky: Sky; says: string; now: number; low: number; high: number; rain: number; wind: number; hours: Hour[]; days: Day[] };

export const cities: City[] = [
  {
    name: "กรุงเทพฯ", sky: "sun", says: "แดดจัด ท้องฟ้าโปร่ง", now: 34, low: 26, high: 36, rain: 10, wind: 9,
    hours: [
      { time: "13:00", sky: "sun", degrees: 34 }, { time: "14:00", sky: "sun", degrees: 35 }, { time: "15:00", sky: "sun", degrees: 36 },
      { time: "16:00", sky: "rain", degrees: 33 }, { time: "17:00", sky: "rain", degrees: 31 }, { time: "18:00", sky: "night", degrees: 30 },
    ],
    days: [
      { name: "วันนี้", sky: "sun", low: 26, high: 36, from: 6, long: 9 }, { name: "เสาร์", sky: "rain", low: 25, high: 33, from: 5, long: 7 },
      { name: "อาทิตย์", sky: "rain", low: 25, high: 32, from: 5, long: 6 }, { name: "จันทร์", sky: "sun", low: 26, high: 35, from: 6, long: 8 },
    ],
  },
  {
    name: "ภูเก็ต", sky: "rain", says: "ฝนตกเป็นช่วง ๆ", now: 28, low: 25, high: 31, rain: 80, wind: 22,
    hours: [
      { time: "13:00", sky: "rain", degrees: 28 }, { time: "14:00", sky: "rain", degrees: 28 }, { time: "15:00", sky: "rain", degrees: 29 },
      { time: "16:00", sky: "sun", degrees: 31 }, { time: "17:00", sky: "sun", degrees: 30 }, { time: "18:00", sky: "night", degrees: 28 },
    ],
    days: [
      { name: "วันนี้", sky: "rain", low: 25, high: 31, from: 5, long: 6 }, { name: "เสาร์", sky: "rain", low: 25, high: 30, from: 5, long: 5 },
      { name: "อาทิตย์", sky: "sun", low: 26, high: 32, from: 6, long: 6 }, { name: "จันทร์", sky: "sun", low: 26, high: 33, from: 6, long: 7 },
    ],
  },
  {
    name: "เชียงใหม่", sky: "night", says: "กลางคืนอากาศเย็น", now: 17, low: 14, high: 28, rain: 0, wind: 5,
    hours: [
      { time: "21:00", sky: "night", degrees: 17 }, { time: "22:00", sky: "night", degrees: 16 }, { time: "23:00", sky: "night", degrees: 16 },
      { time: "00:00", sky: "night", degrees: 15 }, { time: "01:00", sky: "night", degrees: 15 }, { time: "02:00", sky: "night", degrees: 14 },
    ],
    days: [
      { name: "วันนี้", sky: "sun", low: 14, high: 28, from: 0, long: 10 }, { name: "เสาร์", sky: "sun", low: 14, high: 29, from: 0, long: 11 },
      { name: "อาทิตย์", sky: "sun", low: 15, high: 29, from: 1, long: 10 }, { name: "จันทร์", sky: "sun", low: 16, high: 30, from: 1, long: 11 },
    ],
  },
];
