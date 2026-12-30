import "./real.css";

/** real.css is what Tailwind 4.3.5 makes for this file. */
export function Real() {
  return (
    <section className="p-2 space-y-2 bg-white text-black">
      <div className="w-40 h-10 shadow-lg ring-2 ring-red-500">
        <div className="w-20 h-5 ring-1">ring</div>
      </div>
      <div className="w-40 h-10 border-2 border-dashed border-red-500">
        <div className="w-20 h-5 border-2 border-sky-500">solid</div>
      </div>
      <div className="w-40 h-10 bg-linear-to-r from-sky-500 to-pink-500">mix of two</div>
      <div className="w-40 h-10 bg-linear-to-r from-red-500 via-white via-30% to-sky-500 rounded-lg">mix of three</div>
      <div className="w-40 divide-y divide-red-500">
        <p>first</p>
        <p>second</p>
      </div>
      <div className="group w-40 transition-colors select-none">
        <p className="w-fit text-xl tracking-wide bg-white group-hover:bg-sky-500">large</p>
      </div>
      <div className="w-40 h-10 shadow-sm shadow-red-500/50 inset-ring-1 inset-shadow-xs ring-offset-2 ring-offset-white ring-4 ring-sky-500">many</div>
    </section>
  );
}
