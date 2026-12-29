import { command } from "recur";

type Range = { upTo: number };
type Progress = { percent: number; found: number };

// ตัวงานจริงอยู่ใน native/mod.rs เขียนด้วย Rust
export const countPrimes = command<Range, { found: number; seconds: number }, Progress>("primes.count");
