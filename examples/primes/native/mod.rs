//! งานที่ใช้เวลานาน ทำนอกส่วนที่วาดหน้าจอ
use super::commands::*;
use std::time::Instant;

pub fn primes_count(input: PrimesCountInput, job: &Job<PrimesCountEvent>) -> Result<PrimesCountOutput, Failure> {
    if !(input.upTo >= 2.0 && input.upTo <= 4e9) {
        return Err(Failure::new("bad_range", "ใส่ตัวเลขตั้งแต่ 2 ถึง 4,000 ล้าน"));
    }
    let start = Instant::now();
    let top = input.upTo as u64;
    let mut found = 0;
    for n in 2..=top {
        // ทุก 2,000 ตัว: ดูว่าถูกยกเลิกไหม แล้วบอกว่าไปถึงไหน
        if n % 2000 == 0 {
            job.check()?;
            job.latest(PrimesCountEvent { percent: n as f64 / top as f64 * 100.0, found: found as f64 })?;
        }
        found += is_prime(n) as u64;
    }
    Ok(PrimesCountOutput { found: found as f64, seconds: start.elapsed().as_secs_f64() })
}

// วิธีที่ช้าแต่เข้าใจง่าย ตั้งใจให้เป็นงานหนัก
fn is_prime(n: u64) -> bool {
    n == 2 || (n % 2 == 1 && (3..).step_by(2).take_while(|d| d * d <= n).all(|d| n % d != 0))
}
