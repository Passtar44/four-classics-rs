#![forbid(unsafe_code)]

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

const BOOKS: [(&str, &str, &str); 4] = [
    ("西游记", "西遊記", include_str!("../books/西游记.txt")),
    (
        "三国演义",
        "三國演義",
        include_str!("../books/三国演义.txt"),
    ),
    ("水浒传", "水滸傳", include_str!("../books/水浒传.txt")),
    ("红楼梦", "紅樓夢", include_str!("../books/红楼梦.txt")),
];

const HELP: &str = "四大名著，已用 Rust 重写。
用法：chongxie 书名 [目录 | 回数 | 楔子]
书架：西游记、三国演义、水浒传、红楼梦
例如：chongxie 西游记 61

不填回数就从头写到尾。只有《水浒传》有楔子。
";

fn 重写(原文: &str, out: &mut impl Write) -> io::Result<()> {
    out.write_all(原文.as_bytes())
}

// 四位作者对数字的写法没达成一致。按回目切片，不重新排版。
fn chapters(book: &str) -> Vec<&str> {
    let mut starts = vec![0];
    let mut previous = "";
    let mut offset = 0;
    for line in book.split_inclusive('\n') {
        let here = offset;
        offset += line.len();
        let Some((number, rest)) = line
            .trim_start()
            .strip_prefix('第')
            .and_then(|s| s.split_once('回'))
        else {
            continue;
        };
        if number.is_empty()
            || !number
                .chars()
                .all(|n| "〇○零一二三四五六七八九十百".contains(n))
            || !rest.starts_with(['：', ' ', '　', '\r', '\n'])
        {
            continue;
        }
        // 《红楼梦》第四十五回的回目在底本里印了两遍。
        if here != 0 && number != previous {
            starts.push(here);
        }
        previous = number;
    }
    starts.push(book.len());
    starts
        .windows(2)
        .map(|pair| &book[pair[0]..pair[1]])
        .collect()
}

fn contents(chapter: &str, out: &mut impl Write) -> io::Result<()> {
    let mut lines = chapter.lines();
    let first = lines.next().unwrap_or_default().trim();
    write!(out, "{first}")?;
    // 《红楼梦》有几回把标题排在分隔线下方。
    if let Some((_, "")) = first.split_once('回') {
        if let Some(title) = lines
            .map(str::trim)
            .find(|s| !s.trim_matches('-').is_empty())
        {
            write!(out, "　{title}")?;
        }
    }
    writeln!(out)
}

fn run(args: &[String], out: &mut impl Write) -> io::Result<ExitCode> {
    let name = match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => {
            out.write_all(HELP.as_bytes())?;
            return Ok(ExitCode::SUCCESS);
        }
        Some("三國志演義" | "三国志演义") => "三国演义",
        Some(name) => name,
    };
    if args.len() > 2 {
        eprint!("{HELP}");
        return Ok(ExitCode::from(2));
    }
    let Some(&(title, _, book)) = BOOKS.iter().find(|(s, t, _)| name == *s || name == *t) else {
        eprintln!("《{name}》暂未入选四大名著。");
        return Ok(ExitCode::from(2));
    };
    if let Some(selector) = args.get(1) {
        let chapters = chapters(book);
        let preface = usize::from(book.starts_with("楔子"));
        let count = chapters.len() - preface;
        match selector.as_str() {
            "目录" | "目錄" => {
                for chapter in chapters {
                    contents(chapter, out)?;
                }
            }
            "楔子" if preface == 1 => 重写(chapters[0], out)?,
            _ => match selector.parse::<usize>() {
                Ok(n) if (1..=count).contains(&n) => 重写(chapters[n - 1 + preface], out)?,
                _ => {
                    eprintln!("《{title}》这一版只有第 1 到 {count} 回。续写请另开分支。");
                    return Ok(ExitCode::from(2));
                }
            },
        }
    } else {
        重写(book, out)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args, &mut io::stdout().lock()) {
        Ok(status) => status,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("重写失败：{e}");
            ExitCode::FAILURE
        }
    }
}
