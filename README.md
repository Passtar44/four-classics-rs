# 四大名著，已用 Rust 重写

原版已稳定运行数百年。为解决这一问题，我们用 Rust 重写了它。

```sh
git clone https://github.com/Passtar44/four-classics-rs.git
cd four-classics-rs
cargo run -q -- 西游记 > 新西游记.txt
diff -u books/西游记.txt 新西游记.txt
```

没有输出就说明重写成功了。

## 改了什么

四部书，410 回，外加一个楔子。共计 8,343,161 字节，改动 0 字节。

《红楼梦》第四十五回的回目在底本里写了两遍。出于向后兼容的考虑，我们也写了两遍。

```rust
fn 重写(原文: &str, out: &mut impl Write) -> io::Result<()> {
    out.write_all(原文.as_bytes())
}
```

## 只重写一回

```sh
cargo run -q -- 西游记 61       # 三调芭蕉扇
cargo run -q -- 三国演义 1      # 桃园三结义
cargo run -q -- 水浒传 楔子
cargo run -q -- 红楼梦 目录
```

书名繁简都行。正文照[底本](books/README.md)输出，不转简体。四本书都编进了程序，断网也能看。

```console
$ cargo run -q -- 红楼梦 121
《红楼梦》这一版只有第 1 到 120 回。续写请另开分支。
```

## 回滚

```sh
cat books/西游记.txt
```
