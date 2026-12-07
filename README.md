# Security Engineering

An independent defensive study guide for Ross Anderson, *Security Engineering: A Guide to Building Dependable Distributed Systems*, third edition (Wiley, 2020; ISBN 978-1-119-64278-7). Edition and section order follow the [official printed front matter](https://www.cl.cam.ac.uk/archive/rja14/Papers/SEv3-ch00.pdf). Section labels in the notes are paraphrased. Sensitive subjects focus on governance, prevention, harms, resilience and incident response.

## Read the guide

From the repository root run `python3 -m http.server 8000`. Open [the local reader](http://localhost:8000) for the chapter index, section links and text search. The same notes are readable as Markdown. The reader uses pinned CDN scripts for Markdown and syntax highlighting.

## Run the paired local lab

The [archive access policy lab](chapters/06.md) checks all 256 combinations in a small, fictional model of records permissions, including disabled accounts, unknown inputs, team scope and separation of duties. No external dependencies, services, or records are used.

```sh
python3 examples/archive_policy.py
rustc --edition=2021 -D warnings examples/archive_policy.rs -o /tmp/archive-policy
/tmp/archive-policy
```

## Chapter index

### Part I

- [01 · What is Security Engineering?](chapters/01.md)
- [02 · Who is the Opponent?](chapters/02.md)
- [03 · Psychology and Usability](chapters/03.md)
- [04 · Protocols](chapters/04.md)
- [05 · Cryptography](chapters/05.md)
- [06 · Access Control](chapters/06.md)
- [07 · Distributed Systems](chapters/07.md)
- [08 · Economics](chapters/08.md)

### Part II

- [09 · Multilevel Security](chapters/09.md)
- [10 · Boundaries](chapters/10.md)
- [11 · Inference Control](chapters/11.md)
- [12 · Banking and Bookkeeping](chapters/12.md)
- [13 · Locks and Alarms](chapters/13.md)
- [14 · Monitoring and Metering](chapters/14.md)
- [15 · Nuclear Command and Control](chapters/15.md)
- [16 · Security Printing and Seals](chapters/16.md)
- [17 · Biometrics](chapters/17.md)
- [18 · Tamper Resistance](chapters/18.md)
- [19 · Side Channels](chapters/19.md)
- [20 · Advanced Cryptographic Engineering](chapters/20.md)
- [21 · Network Attack and Defence](chapters/21.md)
- [22 · Phones](chapters/22.md)
- [23 · Electronic and Information Warfare](chapters/23.md)
- [24 · Copyright and DRM](chapters/24.md)
- [25 · New Directions?](chapters/25.md)

### Part III

- [26 · Surveillance or Privacy?](chapters/26.md)
- [27 · Secure Systems Development](chapters/27.md)
- [28 · Assurance and Sustainability](chapters/28.md)
- [29 · Beyond “Computer Says No”](chapters/29.md)

The [MIT license](LICENSE) applies only to original companion content and code. The publisher and author retain rights to the text and figures of the underlying book.
