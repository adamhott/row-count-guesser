# row-count-guesser

A command-line tool that estimates the total number of inbound and outbound calls a company makes over a given date range, based on a sample of historical daily call counts.

## How It Works

You provide a sample of up to 15 business days of call data (inbound and outbound counts per day), along with a target date range. The tool calculates a daily average from the sample and extrapolates it across the number of business days (Monday–Friday) in the target range.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2021 or later)
- No external dependencies

## Usage

```bash
cargo run
```

The program will interactively prompt you for:

1. **U** — number of users
2. **N** — number of non-shared phone numbers
3. **Sample data** — inbound and outbound call counts for each sample day (1–15 days)
4. **Date range** — start and end dates in `YYYY-MM-DD` format

It will then print an estimated inbound, outbound, and total call count for the specified range.

## Notes

- Only business days (Monday–Friday) are counted in the target date range
- The estimate assumes call volume is consistent with the sample period
- U and N are assumed to be constant across the estimation period
