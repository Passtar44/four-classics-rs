# 底本

四部书的中文纯文本取自 Project Gutenberg。下表是各自的书目页和电子版制作署名。这里的“原文”指这些电子版的正文，不是某一部古籍的校勘本。

| 文件 | 书目 | 篇幅 | 电子版制作 |
| --- | --- | --- | --- |
| [西游记](西游记.txt) | 吴承恩 [《西遊記》#23962](https://www.gutenberg.org/ebooks/23962) | 100 回 | Leong Joana Kit Ieng |
| [三国演义](三国演义.txt) | 罗贯中 [《三國志演義》#23950](https://www.gutenberg.org/ebooks/23950) | 120 回 | Jian-Lun Huang |
| [水浒传](水浒传.txt) | 施耐庵 [《水滸傳》#23863](https://www.gutenberg.org/ebooks/23863) | 楔子、70 回 | Xiu-Mei Lin |
| [红楼梦](红楼梦.txt) | 曹雪芹 [《紅樓夢》#24264](https://www.gutenberg.org/ebooks/24264) | 120 回 | Wei-yi Kao |

四个书目页都标明作品在美国属于公有领域。按[文本使用说明](https://www.gutenberg.org/policy/license.html)，这里只收录小说正文，去掉电子书平台的页首、页尾及版权说明。书目链接只用于注明来源。仓库不对这些古典作品主张著作权。

## 如何复核

每本书都是下载文件的一段连续字节，从第一回（《水浒传》从楔子）到正文最后一行的行尾。没动标点、异体字、错字或 CRLF 换行。目录会合并重复回目和分行标题，正文不会。书目页以后可能更新，取样时的下载文件指纹在[原始文件校验表](upstream.sha256)里。

| 下载文件 | 起点（从 0 计，字节） | 长度（字节） |
| --- | ---: | ---: |
| [pg23962.txt](https://www.gutenberg.org/cache/epub/23962/pg23962.txt) | 878 | 2243427 |
| [pg23950.txt](https://www.gutenberg.org/cache/epub/23950/pg23950.txt) | 852 | 1843810 |
| [pg23863.txt](https://www.gutenberg.org/cache/epub/23863/pg23863.txt) | 878 | 1612213 |
| [pg24264.txt](https://www.gutenberg.org/cache/epub/24264/pg24264.txt) | 836 | 2643711 |

在仓库根目录运行：

```sh
sha256sum -c books/SHA256SUMS
cargo test --release --locked --offline
```

测试直接调用命令行程序，逐本比较输出与底本，再把每一回和楔子按顺序拼回去，比第二遍。
