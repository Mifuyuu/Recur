# เปิดและบันทึกไฟล์ที่ผู้ใช้เลือก

แอปไม่เห็นไฟล์ในเครื่อง ผู้ใช้เลือกในหน้าต่างของระบบเอง แล้วแอปได้**เฉพาะไฟล์นั้น**

```json
{ "permissions": ["dialog:open", "dialog:save"] }
```

```tsx
import { noFile, openFile, saveFile, saveFileAs, type PickedFile } from "recur";

const [file, setFile] = useState<PickedFile>(noFile);

openFile({
  types: [".txt", ".md"],
  onDone: (file, text) => { setFile(file); setText(text); },
  onError: (e) => setProblem(e.message),
});

saveFile(file, text, { onDone: () => setSaved(true), onError: (e) => setProblem(e.message) });

saveFileAs("บันทึก.txt", text, { onDone: (file) => setFile(file), onError: (e) => setProblem(e.message) });
```

| ฟังก์ชัน | สิทธิ์ | ทำอะไร |
|---|---|---|
| `openFile({ types })` | `dialog:open` | ให้เลือกไฟล์ แล้วอ่านข้อความ |
| `openFiles({ types })` | `dialog:open` | ให้เลือกหลายไฟล์พร้อมกัน (สูงสุด 100 เกินนั้นได้ `too_many`) ได้รายการ `{ file, text }` สำเร็จทั้งหมดหรือไม่สำเร็จเลย |
| `openFolder()` | `dialog:open` | ให้เลือกโฟลเดอร์ ได้ `PickedFolder` (มีแค่ `name` ก่อนเลือกใช้ `noFolder`) |
| `listFolder(folder)` | `dialog:open` | ไล่ชื่อไฟล์ในโฟลเดอร์ที่เลือกรวมโฟลเดอร์ย่อย เช่น `sub/b.txt` (ลึก 8 ชั้น) ถ้ามีเกิน 10,000 ไฟล์จะได้ error `too_many` ไม่ใช่รายชื่อที่ขาดไปบางส่วน |
| `readFolderFile(folder, name)` | `dialog:open` | อ่านไฟล์เดียวในโฟลเดอร์ที่เลือกตามชื่อจาก `listFolder` ได้ `{ file, text }` |
| `saveFileAs(ชื่อที่แนะนำ, ข้อความ, { types })` | `dialog:save` | ให้เลือกที่เก็บ แล้วเขียน |
| `saveFile(file, ข้อความ, { overwrite })` | `dialog:save` | เขียนลงไฟล์ที่เลือกไว้แล้ว ไม่ถามซ้ำ |

- `listFolder` ข้ามชื่อที่ขึ้นต้นด้วยช่องว่าง มี `.recur-` หรือใช้บน Windows ไม่ได้
- ลิงก์ (symlink) ในโฟลเดอร์ที่เลือกจะถูกข้าม จึงใช้โฟลเดอร์เพื่อเข้าถึงไฟล์นอกโฟลเดอร์ไม่ได้ ถ้าใช้ `noFolder` ได้ `no_folder` ส่วนชื่อที่ไม่ใช่ไฟล์ได้ `not_file`
- `PickedFile` มีแค่ `name` แอปไม่รู้ว่าไฟล์อยู่โฟลเดอร์ไหน และเก็บไว้ใช้หลังปิดแอปไม่ได้
- แอปที่มีทั้งสองสิทธิ์ เขียนทับไฟล์ที่ผู้ใช้เปิดได้โดยไม่ถามอีก
- ถ้าผู้ใช้กดยกเลิก `onError` ได้ `cancelled`
- ถ้าโปรแกรมอื่นแก้ไฟล์หลังจากเปิด `saveFile` ได้ `changed` และยังไม่เขียน จะเขียนทับต้องใส่ `overwrite: true`
- เปิดได้เฉพาะไฟล์ข้อความ UTF-8 หรือ UTF-16 ไฟล์ไทยเก่าแบบ TIS-620 หรือ Windows-874 ได้ `not_text`
- บันทึกแล้วรูปแบบเดิมของไฟล์คงอยู่ ทั้งวิธีขึ้นบรรทัดของ Windows และรหัสตัวอักษร
- เขียนไฟล์ใหม่ให้เสร็จก่อนแล้วสลับเข้าแทน จึงไม่เหลือไฟล์ครึ่ง ๆ แต่**ไม่มีชุดสำรอง** เหมือนไฟล์ในโฟลเดอร์ของแอป
- หน้าต่างเลือกไฟล์ทำงานเป็นโปรแกรมแยก แรมที่มันใช้จึงคืนทันทีเมื่อปิด
- บน Linux ต้องมี `zenity` หรือ `kdialog` ส่วน Windows และ macOS ไม่ต้องลงอะไรเพิ่ม
