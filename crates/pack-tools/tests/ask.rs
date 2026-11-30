//! pack-ask: contact details never reach the report; questions are deduplicated after masking; each decision is named by its outcome.

use pack_tools::ask::{for_engine, markdown, outcome, questions, scrub, Outcome, MASK_CODE, MASK_EMAIL, MASK_ID, MASK_PHONE};
use serde_json::json;

#[test]
fn emails_phones_ids_and_codes_are_masked() {
    assert_eq!(scrub("ส่งไปที่ somchai.k@gmail.com ได้ไหม"), format!("ส่งไปที่ {MASK_EMAIL} ได้ไหม"));
    assert_eq!(scrub("โทรกลับ 081-234-5678 นะคะ"), format!("โทรกลับ {MASK_PHONE} นะคะ"));
    assert_eq!(scrub("เบอร์ 0812345678"), format!("เบอร์ {MASK_PHONE}"));
    assert_eq!(scrub("call +66 81 234 5678"), format!("call {MASK_PHONE}"));
    assert_eq!(scrub("โทร 02 800 2525"), format!("โทร {MASK_PHONE}"));
    assert_eq!(scrub("บัตร 1-1037-00123-45-6 ครับ"), format!("บัตร {MASK_ID} ครับ"));
    assert_eq!(scrub("รหัสนักศึกษา 6537001 เกรดออกยัง"), format!("รหัสนักศึกษา {MASK_CODE} เกรดออกยัง"));
}

#[test]
fn dates_years_rounds_and_codes_with_letters_stay() {
    for q in ["รอบ 2 ปีการศึกษา 2570 ปิดรับเมื่อไร", "19-25 ธ.ค. 2569", "สมัคร 2101D05G", "TOEFL iBT 79 ได้ไหม", "ค่าเทอม 60,000 บาท", "ตอนนี้ 10.30 น."] {
        assert_eq!(scrub(q), q, "{q}");
    }
}

#[test]
fn a_pasted_file_is_masked_then_deduplicated() {
    let raw = "# from the inbox\n\nโทร 0812345678 ค่าเทอมเท่าไร\n  โทร 0899999999 ค่าเทอมเท่าไร  \nรอบ 2 ปิดเมื่อไร\n";
    assert_eq!(questions(raw), vec![format!("โทร {MASK_PHONE} ค่าเทอมเท่าไร"), "รอบ 2 ปิดเมื่อไร".to_string()]);
}

#[test]
fn outcomes_and_the_report_hold_no_raw_text() {
    let index = vec![json!({"id": "fees", "title": "ค่าเทอมเท่าไร"}), json!({"id": "r2", "title": "รอบ 2"})];
    let cases = vec![
        json!({"q": format!("โทร {MASK_PHONE} ค่าเทอม"), "route": "kb_act", "entry": "fees"}),
        json!({"q": "รอบไหน", "route": "disambiguate", "offered": ["r2", "fees"]}),
        json!({"q": "ห้องซ้อม", "route": "not_found"}),
        json!({"q": "สวัสดี", "route": "smalltalk"}),
    ];
    let kinds: Vec<Outcome> = cases.iter().map(outcome).collect();
    assert_eq!(kinds, [Outcome::Answered, Outcome::Offered, Outcome::NotFound, Outcome::Other]);
    let md = markdown("วิทยาลัย", "2026-12-01", &index, &cases);
    assert!(md.contains("| ตอบจากคู่มือ | 1 |") && md.contains("| ให้เลือกหัวข้อ | 1 |"), "{md}");
    assert!(md.contains("| รอบไหน | ให้เลือกหัวข้อ | รอบ 2 / ค่าเทอมเท่าไร |"), "{md}");
    assert!(md.contains("ชื่อคนยังไม่ได้ปิด"), "the report says names are not masked");
    assert!(!md.chars().filter(char::is_ascii_digit).collect::<String>().contains("08"), "no phone digits");
}

#[test]
fn the_engine_is_asked_without_mask_words() {
    let masked = scrub("ค่าเทอมแจ๊สเท่าไร ติดต่อกลับ 081-234-5678");
    assert_eq!(for_engine(&masked), "ค่าเทอมแจ๊สเท่าไร ติดต่อกลับ", "a mask word is a topic word: it must not reach the search");
}
