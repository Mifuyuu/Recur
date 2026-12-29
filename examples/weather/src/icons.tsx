/** Icons drawn as shapes. They take the colour of the text around them and stay sharp at any size. */

export function Sun({ size, still = false }: { size: number; still?: boolean }) {
  return (
    <svg className={still ? "icon sun" : "icon sun turning"} width={size} height={size} viewBox="0 0 48 48">
      <path
        d="M24 3v6M24 39v6M3 24h6M39 24h6M9.2 9.2l4.2 4.2M34.6 34.6l4.2 4.2M9.2 38.8l4.2-4.2M34.6 13.4l4.2-4.2"
        fill="none" stroke="currentColor" strokeWidth="3.5" strokeLinecap="round"
      />
      <circle cx="24" cy="24" r="9.5" fill="currentColor" />
    </svg>
  );
}

export function Moon({ size }: { size: number }) {
  return (
    <svg className="icon moon" width={size} height={size} viewBox="0 0 48 48" fill="currentColor">
      <path d="M31 5.5A20 20 0 1 0 43 31 16 16 0 0 1 31 5.5z" />
    </svg>
  );
}

export function Cloud({ size, name = "" }: { size: number; name?: string }) {
  return (
    <svg className={"icon cloud " + name} width={size} height={size} viewBox="0 0 48 48" fill="currentColor">
      <path d="M14 38a10 10 0 0 1-1.4-19.9A13 13 0 0 1 37.6 21 8.6 8.6 0 0 1 36.4 38z" />
    </svg>
  );
}

export function Drop({ size, name = "" }: { size: number; name?: string }) {
  return (
    <svg className={"icon drop " + name} width={size} height={size} viewBox="0 0 24 24" fill="currentColor">
      <path d="M12 2.5c4 5 6.5 8.3 6.5 11.8a6.5 6.5 0 0 1-13 0c0-3.5 2.5-6.8 6.5-11.8z" />
    </svg>
  );
}

export function Wind({ size }: { size: number }) {
  return (
    <svg className="icon" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
      <path d="M3 9h11a3 3 0 1 0-2.8-4M3 14h16a3 3 0 1 1-2.8 4M3 19h7" />
    </svg>
  );
}

export function Refresh({ busy }: { busy: boolean }) {
  return (
    <svg className={busy ? "icon spin" : "icon"} width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
      <path d="M20 5v5h-5M19.5 10A8 8 0 1 0 20 14.5" />
    </svg>
  );
}
