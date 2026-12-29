export type Todo = {
  id: number;
  text: string;
  done: boolean;
};

// สิ่งที่อยู่ในไฟล์ todos.json
export type Saved = {
  todos: Todo[];
  nextId: number;
};

export const FILE = "todos.json";

// รายการตัวอย่าง เห็นเฉพาะครั้งแรกที่เปิดแอป
export const FIRST: Saved = {
  todos: [
    { id: 1, text: "ซื้อน้ำดื่มกับข้าวสาร", done: false },
    { id: 2, text: "ส่งพัสดุที่ไปรษณีย์ก่อนบ่ายสาม", done: true },
    { id: 3, text: "โทรหาแม่", done: false },
  ],
  nextId: 4,
};
