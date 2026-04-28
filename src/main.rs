use std::io::{self, Write};

// ── I/O helpers ───────────────────────────────────────────────────────────────

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()
}

fn read_u64(msg: &str) -> u64 {
    loop {
        match prompt(msg).parse::<u64>() {
            Ok(n) => return n,
            Err(_) => println!("  ✗ Please enter a valid whole number."),
        }
    }
}

fn read_bounded(msg: &str, min: u64, max: u64) -> u64 {
    loop {
        let n = read_u64(msg);
        if n >= min && n <= max {
            return n;
        }
        println!("  ✗ Please enter a number between {} and {}.", min, max);
    }
}

// ── Date logic (no external crates) ──────────────────────────────────────────

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap(year) { 29 } else { 28 },
        _ => 0,
    }
}

/// Parse "YYYY-MM-DD" → (year, month, day), or None if invalid.
fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
    let parts: Vec<&str> = s.splitn(3, '-').collect();
    if parts.len() != 3 {
        return None;
    }
    let year: i32  = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let day: u32   = parts[2].parse().ok()?;
    if month < 1 || month > 12 { return None; }
    if day < 1 || day > days_in_month(year, month) { return None; }
    Some((year, month, day))
}

fn read_date(msg: &str) -> (i32, u32, u32) {
    loop {
        match parse_date(&prompt(msg)) {
            Some(d) => return d,
            None    => println!("  ✗ Please enter a valid date in YYYY-MM-DD format."),
        }
    }
}

/// Convert a calendar date to a Julian Day Number (for arithmetic).
/// Formula: https://en.wikipedia.org/wiki/Julian_day#Converting_Gregorian_calendar_date_to_Julian_Day_Number
fn to_jdn(year: i32, month: u32, day: u32) -> i64 {
    let a = (14 - month as i32) / 12;
    let y = year + 4800 - a;
    let m = month as i32 + 12 * a - 3;
    day as i64
        + (153 * m as i64 + 2) / 5
        + 365 * y as i64
        + y as i64 / 4
        - y as i64 / 100
        + y as i64 / 400
        - 32045
}

/// Day of week from JDN: 0 = Sunday … 6 = Saturday.
fn day_of_week(jdn: i64) -> u32 {
    ((jdn + 1).rem_euclid(7)) as u32
}

/// Count Mon–Fri days between two JDNs, inclusive.
fn business_days(start_jdn: i64, end_jdn: i64) -> u64 {
    if end_jdn < start_jdn { return 0; }
    let mut count = 0u64;
    let mut jdn = start_jdn;
    while jdn <= end_jdn {
        let dow = day_of_week(jdn);
        if dow >= 1 && dow <= 5 { count += 1; }
        jdn += 1;
    }
    count
}

fn fmt_date(year: i32, month: u32, day: u32) -> String {
    format!("{:04}-{:02}-{:02}", year, month, day)
}

fn fmt_u64_commas(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { result.push(','); }
        result.push(ch);
    }
    result.chars().rev().collect()
}

fn fmt_f64_commas(f: f64) -> String {
    fmt_u64_commas(f.round() as u64)
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() {
    println!();
    println!("┌─────────────────────────────────────┐");
    println!("│       Call Volume Estimator         │");
    println!("└─────────────────────────────────────┘");
    println!();

    // Company parameters
    let u = read_u64("  Users (U):                    ");
    let n = read_u64("  Non-shared phone numbers (N): ");

    // Sample data
    println!();
    println!("── Sample Data ──────────────────────────");
    let num_days = read_bounded("  Number of sample days (1–15): ", 1, 15);

    let mut total_inbound:  u64 = 0;
    let mut total_outbound: u64 = 0;

    for i in 1..=num_days {
        println!("  Day {}:", i);
        total_inbound  += read_u64("    Inbound calls:  ");
        total_outbound += read_u64("    Outbound calls: ");
    }

    // Target date range
    println!();
    println!("── Target Date Range ────────────────────");
    let start = read_date("  Start date (YYYY-MM-DD): ");
    let start_jdn = to_jdn(start.0, start.1, start.2);

    let end = loop {
        let d = read_date("  End date   (YYYY-MM-DD): ");
        if to_jdn(d.0, d.1, d.2) >= start_jdn { break d; }
        println!("  ✗ End date must be on or after start date.");
    };
    let end_jdn = to_jdn(end.0, end.1, end.2);

    let target_days = business_days(start_jdn, end_jdn);

    if target_days == 0 {
        println!();
        println!("  ✗ The specified range contains no business days (Mon–Fri).");
        return;
    }

    // Calculate estimates
    let avg_inbound  = total_inbound  as f64 / num_days as f64;
    let avg_outbound = total_outbound as f64 / num_days as f64;
    let est_inbound  = avg_inbound  * target_days as f64;
    let est_outbound = avg_outbound * target_days as f64;
    let est_total    = est_inbound + est_outbound;

    // Output
    println!();
    println!("┌─────────────────────────────────────────────────┐");
    println!("│                    Results                      │");
    println!("├─────────────────────────────────────────────────┤");
    println!("│  Users (U):                  {:>16}   │", fmt_u64_commas(u));
    println!("│  Phone numbers (N):          {:>16}   │", fmt_u64_commas(n));
    println!("├─────────────────────────────────────────────────┤");
    println!("│  Sample days:                {:>16}   │", num_days);
    println!("│  Sample inbound total:       {:>16}   │", fmt_u64_commas(total_inbound));
    println!("│  Sample outbound total:      {:>16}   │", fmt_u64_commas(total_outbound));
    println!("│  Avg daily inbound:          {:>16.1}   │", avg_inbound);
    println!("│  Avg daily outbound:         {:>16.1}   │", avg_outbound);
    println!("├─────────────────────────────────────────────────┤");
    println!("│  Date range:   {}  to  {}   │",
        fmt_date(start.0, start.1, start.2),
        fmt_date(end.0,   end.1,   end.2));
    println!("│  Business days in range:     {:>16}   │", target_days);
    println!("├─────────────────────────────────────────────────┤");
    println!("│  Estimated inbound calls:    {:>16}   │", fmt_f64_commas(est_inbound));
    println!("│  Estimated outbound calls:   {:>16}   │", fmt_f64_commas(est_outbound));
    println!("│  Estimated total calls:      {:>16}   │", fmt_f64_commas(est_total));
    println!("└─────────────────────────────────────────────────┘");
    println!();
}
