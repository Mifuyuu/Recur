export type Task = {
  id: number;
  title: string;
  done: boolean;
};

const WORK = ["ส่งรายงานประจำสัปดาห์", "โทรหาลูกค้า", "ซื้อน้ำดื่มเข้าออฟฟิศ", "ตรวจงานออกแบบ", "จ่ายค่าอินเทอร์เน็ต", "นัดประชุมทีม"];

export function makeTasks(count: number): Task[] {
  return Array.from({ length: count }, (_, i) => ({
    id: i + 1,
    title: `${i + 1}. ${title(i)}`,
    done: i % 7 === 3,
  }));
}

function title(i: number) {
  return WORK.filter((_, n) => n === i % WORK.length).join("");
}
