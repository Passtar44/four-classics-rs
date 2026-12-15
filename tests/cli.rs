use std::fs;
use std::process::{Command, Output};

const BOOKS: [(&str, &str, usize); 4] = [
    ("西游记", "西遊記", 100),
    ("三国演义", "三國志演義", 120),
    ("水浒传", "水滸傳", 70),
    ("红楼梦", "紅樓夢", 120),
];

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chongxie"))
        .args(args)
        .output()
        .unwrap()
}

fn read(args: &[&str]) -> Vec<u8> {
    let output = run(args);
    assert!(output.status.success(), "{args:?} failed");
    assert!(output.stderr.is_empty());
    output.stdout
}

#[test]
fn not_a_byte_of_progress() {
    for (book, alias, _) in BOOKS {
        let original = fs::read(format!("books/{book}.txt")).unwrap();
        for name in [book, alias] {
            assert!(read(&[name]) == original, "正文改变：《{name}》");
        }
    }
}

#[test]
fn no_chapter_left_behind() {
    for (book, _, count) in BOOKS {
        let toc = String::from_utf8(read(&[book, "目录"])).unwrap();
        let mut titles = toc.lines();
        let mut assembled = Vec::new();
        if book == "水浒传" {
            assert!(titles.next().unwrap().starts_with("楔子"));
            assembled.extend(read(&[book, "楔子"]));
        }
        assert_eq!(titles.clone().count(), count, "{book}");
        for (n, title) in (1..=count).zip(titles) {
            let chapter = read(&[book, &n.to_string()]);
            let text = std::str::from_utf8(&chapter).unwrap();
            assert!(text
                .trim_start()
                .starts_with(title.split_once('回').unwrap().0));
            assert!(text.chars().count() > 1000, "{book} {n}");
            assembled.extend(chapter);
        }
        assert!(assembled == read(&[book]), "{book}");
    }
}

#[test]
fn chapters_with_odd_layouts() {
    let toc = String::from_utf8(read(&["紅樓夢", "目錄"])).unwrap();
    assert!(toc.lines().nth(2).unwrap().contains("林黛玉"));
    assert_eq!(toc.matches("第四十五回").count(), 1);
    let text = String::from_utf8(read(&["红楼梦", "45"])).unwrap();
    assert_eq!(text.matches("第四十五回").count(), 2);
    assert!(String::from_utf8(read(&["西游记", "61"]))
        .unwrap()
        .contains("三調芭蕉扇"));
}

#[test]
fn no_sequels() {
    for args in [
        &["西游记", "0"][..],
        &["水浒传", "71"],
        &["红楼梦", "121"],
        &["三国演义", "楔子"],
        &["西游记", "很多"],
        &["西游记", "1", "2"],
        &["第五大名著"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn how_to_read() {
    assert!(read(&[]) == read(&["--help"]));
    assert!(String::from_utf8(read(&["-h"]))
        .unwrap()
        .contains("西游记 61"));
}
