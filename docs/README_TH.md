<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="ปูของ Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>ตรวจพอร์ต Rust เทียบกับโปรแกรมที่มันจะเข้ามาแทนที่</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="เวอร์ชันบน crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="เวอร์ชันบน npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="ดาวบน GitHub"></a>
<a href="#สัญญาอนุญาต"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="สัญญาอนุญาต MIT"></a>
</p>

Rust Anything บันทึกสิ่งที่โปรแกรมทำ เล่นอินพุตชุดเดิมซ้ำกับ Rust แล้วแสดงให้เห็นว่าทั้งสองต่างกันตรงไหน รันได้บนเครื่องของคุณ จะใช้เอเจนต์เขียนโค้ดหรือไม่ก็ได้ ไม่ต้องมีบัญชีและไม่มีเทเลเมทรี

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
CLI ฟรีและโอเพนซอร์ส บันทึกต้นฉบับ เล่นซ้ำกับ Rust แล้วตัดสินผลด้วย gate<br>
<a href="#การติดตั้ง">ติดตั้ง</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
คุ้มไหมที่จะย้ายไป Rust? ช่วงความเร็วที่เพิ่มขึ้นแบบสมจริงและค่า token ของแต่ละแผน พร้อม 52 skill สำหรับการย้ายระบบ<br>
<a href="https://rustanything.ai/pro">ดู Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
แอปสำหรับ Mac ประเมินโปรเจกต์ แล้วพอร์ตฟังก์ชัน CLI หรือเซิร์ฟเวอร์ HTTP<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">ดาวน์โหลดสำหรับ Mac</a>
</td>
</tr>
</table>

[การติดตั้ง](#การติดตั้ง) · [คุ้มไหมที่จะย้ายไป Rust?](#คุ้มไหมที่จะย้ายไป-rust) · [ลองใช้งาน](#ลองใช้งาน) · [ผลลัพธ์](#ผลลัพธ์) · [ภาษา](#ภาษา) · [คำสั่ง](#คำสั่ง) · [ความเป็นส่วนตัว](#ความปลอดภัยและความเป็นส่วนตัว) · [เอกสาร](https://rustanything.ai/) · [คำแปล](translations.md)

## การติดตั้ง

เมื่อติดตั้ง Cargo แล้ว ให้รันคำสั่งเหล่านี้ทีละคำสั่งในโปรเจกต์ที่คุณไว้ใจ

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` ตรวจเครื่องมือของคุณ ถ้ามันรายงานแค่ว่ายังไม่ได้ตั้งค่าเอเจนต์ คุณก็ยังรัน `analyze` และลองตัวอย่างด้านล่างได้ `analyze` [เรียงลำดับตัวเลือกตาม dependency ขณะรันไทม์](how-it-works.md#reading-a-recommendation) และชี้ความเสี่ยงโดยไม่ใช้โมเดลและไม่แก้โค้ดของคุณ

[npm, Homebrew, Scoop, Debian และ Nix](install.md) · [เชื่อมต่อเอเจนต์เขียนโค้ดของคุณ](install.md#agents) · [เอกสาร](https://rustanything.ai/) · [ข้อมูลอ้างอิงสำหรับเอเจนต์](https://rustanything.ai/llms.txt)

## คุ้มไหมที่จะย้ายไป Rust?

ก่อนพอร์ตอะไร ให้วัดการรันจริงหนึ่งครั้งก่อน `worth-it` จะโปรไฟล์การรันนั้นและตอบจากเพดาน ซึ่งก็คือความเร็วสูงสุดที่การรันทั้งหมดจะเพิ่มได้ ถ้าฟังก์ชันหนึ่งไม่ใช้เวลาเลย

```sh
rust-anything worth-it . -- python3 bench.py
```

```text
# Is Rust worth it? Worth a closer look

Porting levenshtein (text.py:1) alone could make the whole run up to 9.34x faster,
at or above the 1.30x target. That is a ceiling: a real port lands below it.

- Best single function: levenshtein (text.py:1), 89% of the run including the calls
  it makes, ceiling 9.34x
- Rough agent cost per function: 0.3M to 3.9M tokens (middle 1.1M); 21 of 32
  recorded ports passed
```

ถ้าแม้แต่การพอร์ตโค้ดของโปรเจกต์เองทั้งหมดก็ยังไปไม่ถึงเป้า มันจะตอบว่า **เก็บต้นฉบับไว้** ค่า token รวบรวมจากการพอร์ตด้วยเอเจนต์ 32 ครั้งที่เราบันทึกไว้ [คำตอบคำนวณอย่างไร](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) เปลี่ยนการวัดเดียวกันนี้ให้เป็นช่วงความเร็วที่เพิ่มขึ้นแบบสมจริง พร้อมค่า token และอัตราผ่านของแต่ละแผน จากพอร์ตที่บันทึกไว้ ข้อมูลที่ส่งออกไปมีเพียง ref ตัวเลข และชื่อแพ็กเกจสาธารณะ ส่วนชื่อฟังก์ชันและชื่อไฟล์อยู่บนคอมพิวเตอร์ของคุณ [Rustify](https://github.com/erkamyaman/rustify) ทำได้ทั้งสองอย่างจากหน้า Assess

คู่มือ (ภาษาอังกฤษ): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [เขียนใหม่ทีละขั้น](https://rustanything.ai/docs/migrate/incremental-rewrite) · [ค่าใช้จ่ายและความเร็วที่ได้](https://rustanything.ai/docs/migrate/cost-and-speedup) · [เทียบกับ PyO3, napi-rs, Hurl และอื่น ๆ](https://rustanything.ai/docs/compare/overview)

## ลองใช้งาน

### พอร์ตจะรอดได้ไหมถ้าจำคำตอบไว้?

เมื่อมี Node.js 22.6+, Rust, Cargo, rustfmt และ Clippy ให้รันการทดลองในตัวนี้ มันจะสร้างโปรเจกต์ชั่วคราว

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

ในการรันของเราบน v6.1.0 พอร์ตแรกคัดลอก **ค่าที่บันทึกไว้ 35 ค่า** ลงในซอร์สของมัน gate จับได้ พอร์ตที่ถูกต้องผ่าน [ดูเทสต์](../tests/selftest.rs)

### จับข้อผิดพลาดในพอร์ตของคุณเอง

ฟังก์ชัน TypeScript ตรวจว่าสตริงมี `@` หรือไม่ พอร์ต Rust แรกใช้ `starts_with` มันคอมไพล์ผ่านและปฏิเสธ `"plain"` ได้ถูกต้อง แต่พลาด `"a@b"`

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

แก้หนึ่งบรรทัด แล้วเล่น **การบันทึกเดิม** ซ้ำ

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[รันตัวอย่างตั้งแต่ต้น](examples/first-port.md) โดยไม่ใช้เอเจนต์ ข้อความที่ยกมาด้านบนแสดงการเรียกที่บันทึกไว้สองครั้ง และการเปรียบเทียบเพิ่มเติม 100 ครั้งจากการรัน gate หนึ่งครั้ง

**ผ่านหมายความว่าอะไร** `diff` เปรียบเทียบพอร์ตกับการบันทึกตามกฎที่เลือก `gate` ที่ผ่านหมายความว่าพอร์ตผ่านการตรวจที่ตั้งค่าไว้ด้านพฤติกรรม คุณภาพการบิลด์ และเทสต์ ในที่ที่รองรับ `gate` จะลองอินพุตใหม่ด้วย ดูในรายงานว่ามี [ความต่างที่ยอมรับ ความล้มเหลวที่ทราบอยู่แล้ว และอินพุตที่ข้ามไป](how-it-works.md#what-loosens-a-verdict) อะไรบ้าง เมื่อผ่าน บรรทัดแรกจะบอกสิ่งที่การทดสอบเหล่านี้ไม่ได้แสดง เช่น เส้นทางข้อผิดพลาดที่ไม่มีการเรียกที่บันทึกไว้ไปถึง อินพุตที่ยังไม่ได้ทดสอบอาจยังทำงานต่างกันได้

[ตรวจว่าการบันทึกพลาดอะไรไป](verification-confidence.md) ด้วย `rust-anything coverage rust/check-rs` รัน `rust-anything confidence rust/check-rs` เพื่อทบทวนหลักฐาน

สำหรับโปรเจกต์ของคุณเอง `rust-anything setup` จะเชื่อมต่อเอเจนต์ของคุณ ตัวอย่างเช่น ถ้าคุณวัดประสิทธิภาพด้วย `node bench.mjs` คำสั่ง `rust-anything go -- node bench.mjs` จะโปรไฟล์งานนั้นและเตรียมงานพอร์ตไว้ให้ เพิ่ม `--agent codex` ก่อน `--` เพื่อ [รันขั้นตอนทั้งหมด](how-it-works.md#the-loop) ซึ่งในโปรเจกต์ที่รองรับสามารถสลับผู้เรียกไปใช้ Rust ได้

## ควรเริ่มจากตรงไหน?

| คำถามของคุณ | ขั้นแรก |
| --- | --- |
| คุ้มไหมที่จะย้ายโปรเจกต์ของฉันไป Rust? | รัน `rust-anything worth-it . -- <your workload>` มันวัดการรันจริงหนึ่งครั้งและบอกว่าเมื่อไรควรเก็บต้นฉบับไว้ |
| ควรย้ายโมดูลไหนก่อน? | [อ่านแผนการย้าย](how-it-works.md#reading-a-recommendation) จาก `rust-anything analyze .` |
| เริ่มก่อนเขียน Rust ได้ไหม? | [จับทราฟฟิก HTTP ในเครื่อง](#ทั้งแอป) บันทึกคำขอและคำตอบแบบเต็มเฉพาะกับข้อมูลสังเคราะห์เท่านั้น |
| เซิร์ฟเวอร์ทั้งสองตอบ 200 คำตอบเปลี่ยนไปหรือเปล่า? | [ดูชื่อเรื่องที่ถูกแก้ทำให้การเล่นซ้ำล้มเหลว](https://rustanything.ai/verify#replay) แล้ว [รันการตรวจแบบเดียวกัน](../demo/real-world/json-server-rs/README.md#check-the-verifier) |
| ยังมีงานที่รันบนต้นฉบับอยู่เท่าไร? | [เปรียบเทียบส่วนที่ตรงกันกับ fallback](#ผลลัพธ์) ก่อนจะถอดต้นฉบับออก |
| Rust จะทำให้ลูปแน่น ๆ เร็วขึ้นไหม? | [วัดต้นทุนของการข้ามขอบเขตระหว่างภาษา](examples/three-rs/README.md#at-what-size-did-batching-pay-off) |

## ทำไม

การเรียกสองครั้งด้านบนรันทุกบรรทัดของฟังก์ชัน TypeScript ถ้าเปลี่ยน `"a@b"` เป็น `"@ab"` พอร์ตที่ผิดจะผ่านทั้งสองเคสด้วย line coverage เท่าเดิม ส่วนที่ยากของการย้ายระบบคือการตัดสินใจว่า **พฤติกรรมไหนต้องคงเดิม** และการเลือกอินพุตที่จะจับการเปลี่ยนแปลงได้

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/th-dark.svg">
    <img src="assets/how-it-works/th-light.svg" width="880" alt="วิเคราะห์โปรเจกต์ บันทึกต้นฉบับ พอร์ตหนึ่งยูนิต แล้วตรวจผลลัพธ์">
  </picture>
</p>

## ผลลัพธ์

ประตูหน้า (front door) ที่เป็น Rust อาจส่งคำขอกลับไปให้โปรแกรมต้นฉบับ คำขอนั้นก็ยังตรงกับการบันทึกได้ **Rust ล้วน** นับเฉพาะการรันที่เสร็จโดยไม่ต้อง fallback แบบนั้น

| โปรเจกต์ | ตรงกับการบันทึก | Rust ล้วน | Fallback ไปต้นฉบับ |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier ให้เอาต์พุตที่เหมือนกันทุกไบต์ ESLint ตรงกันทั้ง stdout, stderr และ exit code ไบนารี json-server ตัวสุดท้ายรองรับคำขอ HTTP ที่บันทึกไว้ทั้ง 514 รายการโดยไม่ใช้ Node

ชื่อโพสต์ที่ถูกแก้ยังคงตอบ 200 แต่การเล่นซ้ำชี้ไปที่เนื้อหาบรรทัด 4 คอลัมน์ 17 [ดูการเล่นซ้ำที่ล้มเหลวและการกู้คืน](https://rustanything.ai/verify#replay)

**ความเร็วขึ้นกับงาน** CLI ของ Prettier ใช้เวลา 0.20 s เทียบกับ 3.63 s บนไฟล์ในรีโป 59 ไฟล์ (**18×**) ส่วนใหญ่ของที่เร็วขึ้นมาจากการไม่ต้องเริ่ม Node ในเบนช์มาร์กแยกที่วอร์มอัปแล้วบน 2,360 ไฟล์ ค่ามัธยฐานของความเร็วที่เพิ่มต่อไฟล์อยู่ที่ประมาณ **7×** ด้วย 50 การเชื่อมต่อ json-server รองรับคำขอ `GET /posts` ได้ 115,000 เทียบกับ 19,700 ครั้งต่อวินาทีในการรันหนึ่งครั้ง

| ไลบรารี | ตรงกัน / บันทึก | สิ่งที่การรันแสดง |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | การเรียกที่เหลือ 467 ครั้งมีพฤติกรรมที่ไม่นิยามของ C ไดรเวอร์ข้ามไปและนับรวมในจำนวนที่ผ่าน |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | การค้นหาแบบ fuzzy บน 50,000 สตริงเร็วขึ้น **32×** เมื่อใช้ทุกคอร์ และ 5.3× บนคอร์เดียว |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | การพาร์สชุด 100,000 สตริงเร็วขึ้น **18×** เมื่อใช้ทุกคอร์ และ 3.4× เมื่อรวมการส่งข้อมูลครั้งแรก |
| [Three-rs math](case-studies.md#three-rs) โดย [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | บน Apple M4 หนึ่งเครื่อง binding Rust แบบกำหนดเองชนะ JS ใน 0/15 คู่การจับเวลาเมื่อส่งหนึ่งเส้นโค้งต่อการเรียก 2/15 ที่ 20 และ 14/15 ที่ 50 [ทั้ง 150 คู่](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | อินพุต held-out อีก 964 รายการก็ตรงกัน มาสก์ตัวเลขเร็วขึ้น **7.6×** ต่อการเรียก รูปแบบเบอร์โทรศัพท์ (0.52×) และ `parseDate` (0.72×) ช้ากว่า JavaScript |

ใช้ `bench` เพื่อวัดต้นทุนของการข้ามขอบเขตระหว่างภาษา สำหรับฟังก์ชันเล็ก ๆ การรวมการเรียกเป็นชุดอาจสำคัญกว่าความเร็วของการเรียกครั้งเดียว [การรันทั้งหมด คำสั่ง และข้อจำกัด](real-world.md)

## วิธีการทำงาน

สำหรับยูนิตเดียว `bridge` จะสร้าง crate ของ Rust และ binding ของมัน รัน `record` กับต้นฉบับ เขียน `src/port.rs` แล้วรัน `build`, `diff` และ `gate` ใช้ `bench` ตรวจว่าผู้เรียกได้ประโยชน์จริงหรือไม่ [ดูคำสั่งตามลำดับ](how-it-works.md#the-loop)

<details>
<summary>รายการตรวจสอบการย้ายระบบ</summary>

1. **บันทึกต้นฉบับก่อน** เริ่มจาก integration test, ไฟล์ golden หรือตัวอย่างคำขอจริงที่ลบข้อมูลอ่อนไหวแล้ว ใช้ `record --from-tests` ในที่ที่รองรับ รวมความล้มเหลวและ [ผลข้างเคียงที่สังเกตได้](how-it-works.md#what-a-call-is-compared-on) ด้วย
2. **ย้ายทีละส่วน** เลือกโมดูลและ endpoint ของมันที่ย้อนกลับได้อย่างอิสระ เปิดทั้งสองเวอร์ชันไว้ ในที่ที่รองรับ `shadow` จะเปรียบเทียบการเรียกขณะที่ต้นฉบับยังเป็นฝ่ายตอบ
3. **ทำให้อินเทอร์เฟซชัดเจน** ใช้ binding ของภาษา C ABI หรือสคีมาคำขอและคำตอบที่ใช้ร่วมกัน ใช้ [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) เพื่อยืนยันการบันทึกต้นฉบับและเล่นเคสเดียวกันซ้ำผ่าน binding Rust ที่บิลด์แล้ว
4. **ทำการแก้ไขที่ซ้ำ ๆ ให้เป็นอัตโนมัติ** สำหรับการเปลี่ยนแปลงที่เกิดซ้ำ เช่นการเปลี่ยนชื่อสัญลักษณ์ ให้ตรวจสคริปต์ที่ให้ผลแน่นอนหนึ่งครั้ง ทดสอบบน fixture แล้วเล่นเอาต์พุตของมันซ้ำใน CI [กฎของโปรเจกต์](how-it-works.md#port-rules) ช่วยชี้ทางให้เอเจนต์ เทสต์เป็นตัวบังคับพฤติกรรม
5. **เลือกว่าจะใช้ AI เมื่อไร** ให้ตัวสร้างโค้ดจัดการ binding ขอให้เอเจนต์ร่างโค้ดที่ไม่คุ้นเคยหรือเสนอ edge case เมื่อเป็นประโยชน์ คุณเขียนพอร์ตและรันการตรวจทั้งหมดได้โดยไม่ต้องใช้โมเดล
6. **ตรวจทานก่อนปล่อย** ให้คนตรวจโค้ดที่สร้างขึ้น ความต่างที่อธิบายไม่ได้ และข้อยกเว้นที่เสนอมา สำหรับบริการ ให้ [ทดสอบการย้อนกลับ](rollout.md#exercise-the-kill-switch-before-anything-moves) ก่อน แล้วใช้พร็อกซีของคุณส่งทราฟฟิกส่วนน้อยไปที่ Rust และเปรียบเทียบผล
7. **กำหนดวันปลดระวาง** ระบุเจ้าของ และตกลงกันว่าต้องมีหลักฐานอะไรจึงจะลบเส้นทางเดิมได้ ก่อนสลับระบบ ให้ตรวจทราฟฟิกจริง แก้ fallback ที่เหลือ และยืนยันแผนย้อนกลับ

**กำลังอัปเกรดพอร์ตที่มีอยู่?** ถ้า gate ครั้งล่าสุดเก็บไว้เพียงจำนวนรายการใน `known-diffs.jsonl` ให้ตรวจรายการเหล่านั้นหนึ่งครั้ง ถ้ายังยอมรับอยู่ ให้รัน `gate` อีกครั้งพร้อม `--accept-known-diffs N` ที่มันพิมพ์ออกมา ตอนนี้การแทนที่ข้อยกเว้นที่ตรวจแล้วต้องตรวจใหม่ แม้จำนวนจะเท่าเดิม

</details>

### ทั้งแอป

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="บันทึกคำขอจริง ย้ายยูนิตไป Rust และตรวจ fallback ที่เหลือก่อนถอดต้นฉบับออก">
  </picture>
</p>

**มีแค่เซิร์ฟเวอร์ต้นฉบับ?** [จับทราฟฟิก HTTP ในเครื่อง](whole-apps.md#capture-http-traffic-from-one-server) ก่อนเขียน Rust สิ่งนี้บันทึกเวลา รหัสสถานะ และขนาดเนื้อหา เพิ่ม `--save-cases` เฉพาะกับข้อมูลทดสอบสังเคราะห์ เพื่อเก็บคำขอและคำตอบเป็นข้อความธรรมดาไว้เล่นซ้ำ

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

สำหรับ CLI หรือเซิร์ฟเวอร์ `app record` จะจับการโต้ตอบจริง รวมผลข้างเคียงที่คุณสนใจด้วย เช่น [webhook, อีเมล หรือการเปลี่ยนแปลงในฐานข้อมูล](whole-apps.md#side-effects-email-webhooks-and-databases) `app front-door` ให้ Rust จัดการคำขอบางส่วนและส่งต่อส่วนที่เหลือ ใช้ `app replay` ติดตามทั้งส่วนที่ตรงกันและ fallback ขณะที่คุณย้ายแต่ละเส้นทาง

รัน `rust-anything obligations . --check` เพื่อหาช่องว่างและตรวจข้อยกเว้นที่เสนอมา เมื่อการเล่นซ้ำผ่านโดยไม่มี fallback เลยและทุกยูนิตผ่าน gate ของตัวเอง `app lift` จะสร้างแอป Rust ที่ทำงานได้ด้วยตัวเอง [คู่มือย้ายทั้งแอป](whole-apps.md) · [การปล่อยและการย้อนกลับ](rollout.md) · [ขีดจำกัดของการตรวจสอบ](how-it-works.md#what-it-cant-catch)

## กรณีศึกษา

- **[Three-rs](case-studies.md#three-rs)**: พอร์ต Rust ของ Three.js ที่แสงไฟเคลื่อนที่เร็วเป็นสองเท่า งาน CPU สี่แบบเล่นซ้ำแล้วตรงกัน ทางลัดที่จงใจฝังไว้ผ่านการตรวจ 4,308 ครั้ง จนอินพุตใหม่ 504 รายการจับได้
- **[Anthropic ทำอย่างไร](case-studies.md#how-anthropic-did-it)**: รันโมเดลครั้งเดียว แล้วเล่นเอาต์พุตของมันซ้ำกับทั้งสองเวอร์ชัน ใช้ CPU ต่อคำขอน้อยลงประมาณ 70% หลังย้าย Messages API ไป Rust
- **[Shopify ทำอย่างไร](case-studies.md#how-shopify-did-it)**: Storefront Renderer จาก Ruby เป็น Rust ในราว 90 วัน โดยมีตัวอย่างที่บันทึกไว้ตัดสินทุกการเปลี่ยนแปลง ใช้ CPU ครึ่งเดียวและเวลาตอบกลับมัธยฐานลดลงครึ่งหนึ่ง

## ภาษา

| ภาษา | สถานะ | ตรวจกับ |
| --- | --- | --- |
| TypeScript/JavaScript | ยืนยันแล้ว | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | ยืนยันแล้ว | `colorsys` ของ CPython (2,400/2,400 เคส) |
| Go | ยืนยันแล้ว | `path` ของ Go (2,642/2,642) |
| Ruby | ยืนยันแล้ว | `shellwords` จาก Ruby 3.3 (1,617/1,617) |
| Java | ยืนยันแล้ว | JDK 21 ผ่าน facade (4,492/4,492) |
| C | ยืนยันแล้ว | libavutil ของ ffmpeg, glibc |
| C# | ยืนยันแล้ว | Google.Protobuf (2,941/2,941) |
| PHP | ยืนยันแล้ว | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | ทดสอบแล้ว | fixture ของรีโปนี้; Android บนทีวีหนึ่งเครื่อง ตรงกัน 279 จาก 291 เคส อีก 12 เคสยังไม่ได้ตรวจสอบ |
| PowerShell | ทดสอบแล้ว | fixture ของรีโปนี้ |
| Swift | ทดสอบแล้ว | fixture ของรีโปนี้ |

**ยืนยันแล้ว** หมายถึงพอร์ตครบทั้งกระบวนการบนโค้ดจริงที่คนอื่นเขียน ส่วน **ทดสอบแล้ว** หมายถึงครอบคลุมด้วยเทสต์ของรีโปนี้บน fixture ทุกการรัน พร้อมวันที่และวิธีตรวจ: [STATUS.md](STATUS.md)

## คำสั่ง

<details>
<summary>แสดงรายการคำสั่งทั้งหมด</summary>

| คำสั่ง | ทำอะไร |
| --- | --- |
| `rust-anything go -- <workload>` | โปรไฟล์งานและเตรียมพอร์ต เพิ่ม `--agent` เพื่อให้เอเจนต์ทำต่อจนถึงการตรวจสอบและเบนช์มาร์ก |
| `rust-anything worth-it <repo> -- <workload>` | การพอร์ตคุ้มไหม? เพดานที่วัดได้ ฟังก์ชันที่ควรพอร์ตที่สุด และค่า token โดยประมาณ (`--target 1.5`) |
| `rust-anything projects <folder>` | แสดงรายการโปรเจกต์ในโฟลเดอร์: ภาษา จำนวนยูนิตที่ดูเหมือนพอร์ตได้ และผล `worth-it` ที่บันทึกไว้ (`--results`) อ่านอย่างเดียว ไม่รันโค้ดของโปรเจกต์ |
| `rust-anything analyze <repo>` | แผนย้ายที่จัดลำดับแล้ว: ยูนิต ความพร้อม ความเสี่ยง dependency |
| `rust-anything profile <repo> -- <workload>` | ส่วนไหนร้อนภายใต้งานจริง และอะไรควรพอร์ตหรือรวมเป็นชุด |
| `rust-anything bridge <repo> <unit>` | crate ของ Rust พร้อม binding สำหรับหนึ่งยูนิต และ stub ใน `src/port.rs` |
| `rust-anything record <crate>` | บันทึกสิ่งที่ต้นฉบับคืนค่า โยนออกมา และพิมพ์ออกมา (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | ทุกสถานะที่คลาสไปถึง แต่ละสถานะด้วยลำดับการเรียกที่สั้นที่สุด (`--dot` วาดกราฟ) |
| `rust-anything diff <crate>` | เปรียบเทียบพอร์ตกับการบันทึกและแสดงความต่าง |
| `rust-anything bench <crate> --batch-sweep <function>` | สำหรับชุด N-API ของ JS/TS ที่สร้างขึ้น หาขนาดที่เล็กที่สุดในบรรดาที่ทดสอบซึ่งชนะ JS อย่างต่อเนื่อง [วิธีการและข้อจำกัด](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | จับเวลาต้นฉบับและ Rust บนเคสที่บันทึกไว้ รวมบริดจ์ด้วย ระบุ load average และเวอร์ชัน Node และเตือนเมื่อค่าใดผิดปกติ |
| `rust-anything fuzz <crate>` | อินพุตใหม่ผ่านทั้งสองฝั่ง: สิ่งที่การบันทึกไม่ได้ครอบคลุม |
| `rust-anything gate <crate>` | ตรวจการบันทึก พฤติกรรม การบิลด์ เทสต์ และการตัดสินใจจากการรีวิว |
| `rust-anything selftest` | วางพอร์ตที่ผิดไว้ในโฟลเดอร์ชั่วคราวและตรวจว่า `diff` และ `gate` ปฏิเสธทุกตัว |
| `rust-anything enable` / `disable <crate>` | สลับผู้เรียกไปใช้ Rust หรือสลับกลับ |
| `rust-anything report <crate>` | `REPORT.md` และการ์ดสำหรับ pull request |
| `rust-anything contract` | ตรวจ [การบันทึกต้นฉบับและบริดจ์ที่บิลด์แล้ว](how-it-works.md#check-one-boundary-in-two-jobs) แยกจากกัน |
| `rust-anything app inspect` | กรอง [trace HTTP แบบออฟไลน์](whole-apps.md#inspect-a-capture-offline) ตามสถานะ เมธอด และ latency |
| `rust-anything app shadow-replay` | [เล่นการเรียก dependency ที่บันทึกไว้ซ้ำตามลำดับ](shadow-replay.md) และหาจุดที่ไม่ตรงกันจุดแรก |
| `rust-anything app client-check` | [ตรวจพฤติกรรมของไคลเอนต์](shadow-replay.md#check-a-client-port) เทียบกับแผนทดสอบออฟไลน์เจ็ดแผน |
| `rust-anything app shadow` | เปรียบเทียบ [คำขออ่านทุกลำดับที่ N ของเส้นทางหนึ่ง](whole-apps.md#shadow-live-traffic) ขณะที่ต้นฉบับเป็นฝ่ายตอบ |
| `rust-anything app capture` | trace เซิร์ฟเวอร์ในเครื่องหนึ่งตัว และเลือกบันทึกเคส HTTP ไว้เล่นซ้ำได้ |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | พอร์ตทั้ง CLI หรือทั้งเซิร์ฟเวอร์ |
| `rust-anything app handoff <repo> --build <binary>` | ตรวจว่าต้นฉบับกับพอร์ตอ่านไฟล์ของกันและกันได้ ก่อนปล่อยใช้งานและเผื่อย้อนกลับ (CLI) |
| `rust-anything obligations <repo>` | สิ่งที่ต้นฉบับมีให้ และเมื่อใช้ `--check` จะบอกว่าอะไรยังขวาง `app lift` อยู่ |
| `rust-anything result <id>` | อ่านบางส่วนของผลลัพธ์ที่ใหญ่เกินกว่าจะให้ทั้งหมด (`--detail summary` หรือ `auto` เก็บไว้) ด้วย JSON pointer, `--match` และเป็นหน้า |
| `rust-anything rules <repo> --add "<rule>"` | พฤติกรรมที่คุณแก้ไว้ ถูกเก็บไว้ในการพอร์ตทุกครั้งหลังจากนั้น |
| `rust-anything map <repo>` | ทุกยูนิต พร้อม crate เคส และ diff ล่าสุด |
| `rust-anything drift <crate>` | ถามต้นฉบับด้วยทุกอินพุตที่บันทึกไว้อีกครั้ง และแสดงทุกคำตอบที่เปลี่ยนไป: เก่า ใหม่ และพอร์ตให้คำตอบไหน |
| `rust-anything cases <crate>` | ต่อฟังก์ชัน: จำนวนเคส สัดส่วนที่โยนข้อผิดพลาด ข้อผิดพลาดที่พบบ่อย; `--stats` เพิ่มชนิดของค่าต่ออาร์กิวเมนต์และผลลัพธ์; `--minimize` แสดงเคสที่ไม่ได้เพิ่มอะไรใหม่ |
| `rust-anything log <repo>` | ทุกการเปิดหรือปิด และผลของ wire, lift และ gate ทุกครั้ง จาก `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | ติดตั้งให้เอเจนต์ ตรวจรันไทม์ เซิร์ฟเวอร์ MCP |

</details>

## ความปลอดภัยและความเป็นส่วนตัว

การบันทึกจะรันโค้ดจริงของต้นฉบับ ให้ทำงานบนสำเนา และชี้เซิร์ฟเวอร์ไปที่ฐานข้อมูลทดสอบ
`record --sandbox` และ `app record --sandbox` รันโดยไม่มีเครือข่าย รีโปเป็นแบบอ่านอย่างเดียว
และจำกัด CPU (sandbox-exec บน macOS, bubblewrap บน Linux; `doctor` ตรวจว่ามีหรือไม่) บน macOS
ไม่มีการจำกัดหน่วยความจำ และเส้นทางบน Linux ยังไม่เคยรันจริง (ดู [STATUS](STATUS.md))

rust-anything ทำงานบนเครื่องของคุณ ตัว CLI, เซิร์ฟเวอร์ MCP ในเครื่อง และ skill ที่มาด้วยกัน ไม่ส่งโค้ด การบันทึก หรือผลลัพธ์ของคุณไปที่ใด ไม่เก็บเทเลเมทรี และไม่ต้องมีบัญชี สิ่งที่ออกไปยังเครือข่ายมีเพียงสิ่งที่คุณหรือเอเจนต์ของคุณรัน ได้แก่ Cargo, ตัวจัดการแพ็กเกจที่ต้นฉบับของคุณต้องใช้ และฐานข้อมูล RustSec เมื่อ `gate` รัน `cargo deny` หรือ `cargo audit` รายละเอียด: [ความเป็นส่วนตัว](privacy.md)

## บริการให้คำปรึกษา

กำลังย้ายโค้ดเบสไปเป็น Rust อยู่หรือเปล่า? มีบริการให้คำปรึกษาด้านการย้ายระบบไปใช้ Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## ผู้สนับสนุน

<p align="center">
  สร้างใน Türkiye 🇹🇷 โดย <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything ฟรีและเป็นโอเพนซอร์ส ถ้ามันช่วยงานของคุณ การสนับสนุนของคุณช่วยให้โครงการเดินหน้าต่อ
</p>

<p align="center"><sub>ความปลอดภัยของคุณมาเป็นอันดับแรก: ผู้สนับสนุนจะได้รับโลโก้และลิงก์ในส่วนนี้ และการขอบคุณบนโซเชียลมีเดีย ไม่มีการรับเงินเพื่อเชียร์สินค้าและไม่มีคู่มือแนะนำผู้ให้บริการ AI API ภายนอก ดังนั้นจะไม่มีสิ่งใดในนี้ชี้นำโค้ด คีย์ หรือข้อมูลของคุณไปยังที่ที่คุณไม่ได้เลือก</sub></p>

<p align="center"><sub><b>Rust Anything ไม่มีเหรียญหรือโทเคนใด ๆ</b> ใครก็ตามที่เสนอหรือขายสิ่งนี้ไม่เกี่ยวข้องกับโปรเจกต์นี้หรือกับผม อย่าไว้ใจสิ่งที่น่าสงสัยที่ใช้ชื่อเหล่านี้</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Company sponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Company sponsor: HydraLabs">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/partner-dark.svg">
      <img src="assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/domain-dark.svg">
      <img src="assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/sponsors-dark.svg">
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsors: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">ต้องการสนับสนุนในนามบริษัท หรือเรื่องอื่น ๆ? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## สัญญาอนุญาต

ใช้สัญญาอนุญาต [MIT](../LICENSE-MIT) © [Erkam Yaman](https://github.com/erkamyaman) โค้ดที่พอร์ตและโค้ดที่สร้างขึ้นในคลังของคุณเป็นของคุณ

เว้นแต่คุณจะระบุไว้เป็นอย่างอื่นอย่างชัดเจน การมีส่วนร่วมใด ๆ ที่คุณตั้งใจส่งเพื่อรวมเข้าใน rust-anything จะอยู่ภายใต้สัญญาอนุญาต MIT โดยไม่มีข้อกำหนดหรือเงื่อนไขเพิ่มเติม

## ชุมชน

### มีส่วนร่วม

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="อันดับ Rust รายวันบน Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="อันดับ Rust รายสัปดาห์บน Trendshift" width="250" height="55"/></a>
</p>

คำถามและไอเดียที่ [Discord](https://discord.gg/FXhUEA8eBR) บั๊กและคำขอที่ [issues](https://github.com/erkamyaman/rust-anything/issues)

ผู้ร่วมพัฒนาทุกคนจะได้รับเหรียญตราและการ์ดสำหรับแชร์ในภาษาของตัวเอง: [ค้นหาของคุณ](https://github.com/erkamyaman/rust-anything/discussions/1508)

### ไม่มีโทเคนคริปโต

Rust Anything ไม่มีเหรียญหรือโทเคนใด ๆ และจะไม่มีตลอดไป โทเคนที่ใช้ชื่อโปรเจกต์นี้หรือชื่อของผมไม่ใช่ของเรา ไม่ได้รับเงินเพื่อโปรเจกต์นี้ และไม่ได้รับการสนับสนุนจากเรา โปรดอย่าซื้อ
