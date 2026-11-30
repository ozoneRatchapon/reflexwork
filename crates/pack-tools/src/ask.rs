//! Real questions from an agency's inbox, asked of its built site (plan 018: "real questions from applicants"). The owner pastes what
//! people wrote (one question per line); before anything is decided or written, contact details are masked ([`scrub`]), then each
//! question goes through the engine the page runs ([`crate::golden::case`]) and the report says what kind of answer it got and from
//! which entry. The raw text is never written: the report holds the masked questions only.
//!
//! Masked: e-mail addresses, phone numbers and 13-digit ID numbers (9+ digits, spaces / dashes / dots allowed between them, or a
//! leading `+`), student-style codes (7-8 digits in a row). NOT masked: names. A person's name in a question stays; the owner removes
//! it before sharing the report.

use serde_json::Value;

/// What a masked span becomes.
pub const MASK_EMAIL: &str = "[อีเมล]";
pub const MASK_PHONE: &str = "[เบอร์โทร]";
pub const MASK_ID: &str = "[เลขประจำตัว]";
pub const MASK_CODE: &str = "[รหัส]";

fn email_local(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

fn email_domain(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-')
}

/// `text` with every e-mail address replaced by [`MASK_EMAIL`].
fn mask_emails(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '@' {
            let start = (0..i).rev().take_while(|&k| email_local(chars[k])).last();
            let end = (i + 1..chars.len()).take_while(|&k| email_domain(chars[k])).last();
            if let (Some(s), Some(e)) = (start, end) {
                let domain: String = chars[i + 1..=e].iter().collect();
                let domain = domain.trim_end_matches('.');
                if domain.contains('.') && !domain.starts_with('.') {
                    let local_len = i - s;
                    for _ in 0..local_len {
                        out.pop();
                    }
                    out.push_str(MASK_EMAIL);
                    i = i + 1 + domain.chars().count();
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// `text` with phone numbers, ID numbers and student-style codes masked (see the module notes).
fn mask_numbers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let plus = chars[i] == '+' && chars.get(i + 1).is_some_and(char::is_ascii_digit);
        if !(chars[i].is_ascii_digit() || plus) || (i > 0 && chars[i - 1].is_ascii_alphanumeric()) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // the run: digits, with one separator at a time between them
        let mut end = i + usize::from(plus);
        let (mut digits, mut contiguous, mut last_digit) = (0, true, end);
        while end < chars.len() {
            match chars[end] {
                c if c.is_ascii_digit() => {
                    digits += 1;
                    last_digit = end;
                    end += 1;
                }
                ' ' | '-' | '.' if chars.get(end + 1).is_some_and(char::is_ascii_digit) && digits > 0 => {
                    contiguous = false;
                    end += 1;
                }
                _ => break,
            }
        }
        let next_alnum = chars.get(last_digit + 1).is_some_and(char::is_ascii_alphanumeric);
        let mask = match (digits, contiguous, plus) {
            _ if next_alnum => None,
            (13, _, false) => Some(MASK_ID),
            (9.., _, _) | (_, _, true) => Some(MASK_PHONE),
            (7 | 8, true, false) => Some(MASK_CODE),
            _ => None,
        };
        match mask {
            Some(m) => {
                out.push_str(m);
                i = last_digit + 1;
            }
            None => {
                out.extend(&chars[i..=last_digit]);
                i = last_digit + 1;
            }
        }
    }
    out
}

/// A question with contact details masked and whitespace collapsed.
pub fn scrub(question: &str) -> String {
    let masked = mask_numbers(&mask_emails(question));
    masked.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What the engine is asked: the masked question without its mask words. A mask word is a topic word ("[เบอร์โทร]" would send a fee
/// question to the contact entry); the page itself gets the digits, which weigh next to nothing, so dropping them is the closer stand-in.
pub fn for_engine(masked: &str) -> String {
    let mut q = masked.to_string();
    for m in [MASK_EMAIL, MASK_PHONE, MASK_ID, MASK_CODE] {
        q = q.replace(m, " ");
    }
    q.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The questions of a pasted file: one per line, `#` lines and blank lines skipped, masked, without repeats (first kept).
pub fn questions(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in raw.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let q = scrub(line);
        if !q.is_empty() && !out.contains(&q) {
            out.push(q);
        }
    }
    out
}

/// The kind of answer a decision is, in the owner's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// one entry answered
    Answered,
    /// the page offered two or three entries to choose from
    Offered,
    /// nothing in the manual answered: the contact button
    NotFound,
    /// small talk, wellbeing, personal data, restart, other script, ...: a fixed reply, no entry
    Other,
}

impl Outcome {
    pub fn label(self) -> &'static str {
        match self {
            Outcome::Answered => "ตอบจากคู่มือ",
            Outcome::Offered => "ให้เลือกหัวข้อ",
            Outcome::NotFound => "ตอบไม่ได้ (ส่งต่อเจ้าหน้าที่)",
            Outcome::Other => "คำตอบมาตรฐาน (ทักทาย/ข้อมูลส่วนตัว/อื่น ๆ)",
        }
    }
}

/// The outcome of one recorded case (see [`crate::golden::case`]).
pub fn outcome(case: &Value) -> Outcome {
    match (case["route"].as_str(), case["entry"].is_string(), case["offered"].as_array().is_some_and(|o| !o.is_empty())) {
        (Some("not_found"), _, _) => Outcome::NotFound,
        (_, true, _) => Outcome::Answered,
        (_, _, true) => Outcome::Offered,
        _ => Outcome::Other,
    }
}

fn title_of<'a>(index: &'a [Value], id: &'a str) -> &'a str {
    index.iter().find(|e| e["id"].as_str() == Some(id)).and_then(|e| e["title"].as_str()).unwrap_or(id)
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

/// The report: counts per outcome, then every masked question with its outcome and entry (or the entries offered).
pub fn markdown(agency: &str, today: &str, index: &[Value], cases: &[Value]) -> String {
    let n = cases.len();
    let mut out = format!(
        "# คำถามจริง: {agency}\n\nวันที่ตัดสิน: {today} · คำถาม {n} ข้อ (ไม่ซ้ำ, ปิดอีเมล เบอร์โทร เลขประจำตัวแล้ว **ชื่อคนยังไม่ได้ปิด** ตรวจก่อนส่งต่อ)\n\
\"ตอบจากคู่มือ\" = ได้คำตอบจากหัวข้อนั้น ไม่ได้แปลว่าถูก: เจ้าของเนื้อหาอ่านคอลัมน์หัวข้อแล้วตัดสิน\n\n| ผล | ข้อ |\n|---|---|\n"
    );
    for o in [Outcome::Answered, Outcome::Offered, Outcome::NotFound, Outcome::Other] {
        let k = cases.iter().filter(|c| outcome(c) == o).count();
        out.push_str(&format!("| {} | {k} |\n", o.label()));
    }
    out.push_str("\n| คำถาม | ผล | หัวข้อ |\n|---|---|---|\n");
    for c in cases {
        let o = outcome(c);
        let topic = match o {
            Outcome::Answered => title_of(index, c["entry"].as_str().unwrap_or("")).to_string(),
            Outcome::Offered => {
                let ids = c["offered"].as_array().into_iter().flatten().filter_map(Value::as_str);
                ids.map(|id| title_of(index, id)).collect::<Vec<_>>().join(" / ")
            }
            Outcome::NotFound => String::new(),
            Outcome::Other => c["route"].as_str().unwrap_or("").to_string(),
        };
        out.push_str(&format!("| {} | {} | {} |\n", cell(c["q"].as_str().unwrap_or("")), o.label(), cell(&topic)));
    }
    out
}
