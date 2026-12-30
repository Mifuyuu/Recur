import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <button>
        <svg
          viewBox="0 0 16 16"
          width="16"
          height="16"
          aria-hidden="true"
        >
          <path
            d="M8 3v10M3 8h10"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
          />
        </svg>
        เพิ่ม
      </button>
      <button className="ui-outline">
        <svg
          viewBox="0 0 16 16"
          width="16"
          height="16"
          aria-hidden="true"
        >
          <path
            d="M8 2.5v8M4.5 7 8 10.5 11.5 7M3 13.5h10"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
        ดาวน์โหลด
      </button>
    </div>
  );
}
