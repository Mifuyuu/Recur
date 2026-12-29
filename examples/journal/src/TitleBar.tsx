// แถบหัวหน้าต่างที่วาดเอง ส่วนที่ลากได้อยู่ใน app.css (app-region: drag)
import { useWindow } from "recur";
import type { ReactNode } from "recur";

export function TitleBar({ title, children }: { title: string; children: ReactNode }) {
  const { maximized, focused } = useWindow();
  return (
    <header className={focused ? "bar" : "bar away"}>
      <svg className="mark" viewBox="0 0 16 16" width="16" height="16">
        <rect x="2" y="1.5" width="12" height="13" rx="2.5" fill="currentColor" />
        <path d="M5 5.5h6M5 8h6M5 10.5h3.5" stroke="#ffffff" strokeWidth="1.2" strokeLinecap="round" />
      </svg>
      <span className="name">{title}</span>
      {children}
      <button className="win" windowButton="minimize">
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0 5h10" stroke="currentColor" /></svg>
      </button>
      <button className="win" windowButton="maximize">
        {maximized
          ? <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2" fill="none" stroke="currentColor" /></svg>
          : <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0.5 0.5h9v9h-9z" fill="none" stroke="currentColor" /></svg>}
      </button>
      <button className="win shut" windowButton="close">
        <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0 0l10 10M10 0L0 10" stroke="currentColor" /></svg>
      </button>
    </header>
  );
}
