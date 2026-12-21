<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything का केकड़ा">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>किसी Rust पोर्ट को उस प्रोग्राम से मिलाकर जाँचें जिसकी जगह वह ले रहा है।</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io वर्ज़न"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm वर्ज़न"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub स्टार"></a>
<a href="#लाइसेंस"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT लाइसेंस"></a>
</p>

Rust Anything रिकॉर्ड करता है कि कोई प्रोग्राम क्या करता है, वही इनपुट Rust पर फिर से चलाता है और दिखाता है कि दोनों कहाँ अलग हैं। इसे लोकल चलाएँ, कोडिंग एजेंट के साथ या उसके बिना। न कोई अकाउंट, न टेलीमेट्री।

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
मुफ़्त, ओपन सोर्स CLI। मूल प्रोग्राम रिकॉर्ड करें, उसे Rust पर फिर से चलाएँ, नतीजे को gate से जाँचें।<br>
<a href="#इंस्टॉल">इंस्टॉल करें</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
क्या Rust फ़ायदेमंद है? स्पीडअप की यथार्थवादी रेंज और हर योजना की token लागत, साथ में 52 माइग्रेशन skill।<br>
<a href="https://rustanything.ai/pro">Pro देखें</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac ऐप। किसी प्रोजेक्ट का आकलन करें, फिर एक फ़ंक्शन, CLI या HTTP सर्वर पोर्ट करें।<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac के लिए डाउनलोड करें</a>
</td>
</tr>
</table>

[इंस्टॉल](#इंस्टॉल) · [क्या Rust फ़ायदेमंद है?](#क्या-rust-फ़ायदेमंद-है) · [आज़माएँ](#आज़माएँ) · [नतीजे](#नतीजे) · [भाषाएँ](#भाषाएँ) · [कमांड](#कमांड) · [प्राइवेसी](#सुरक्षा-और-प्राइवेसी) · [डॉक्यूमेंटेशन](https://rustanything.ai/) · [अनुवाद](translations.md)

## इंस्टॉल

Cargo इंस्टॉल होने पर, किसी भरोसेमंद प्रोजेक्ट में ये कमांड एक-एक करके चलाएँ।

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` आपके टूल जाँचता है। अगर यह सिर्फ़ एजेंट सेटअप की कमी बताता है, तब भी आप `analyze` चला सकते हैं और नीचे दिया उदाहरण आज़मा सकते हैं। `analyze` [उम्मीदवारों को रनटाइम निर्भरता के क्रम में रखता है](how-it-works.md#reading-a-recommendation) और कोई मॉडल इस्तेमाल किए या आपका कोड बदले बिना जोखिमों को चिह्नित करता है।

[npm, Homebrew, Scoop, Debian और Nix](install.md) · [अपना कोडिंग एजेंट जोड़ें](install.md#agents) · [डॉक्यूमेंटेशन](https://rustanything.ai/) · [एजेंटों के लिए रेफ़रेंस](https://rustanything.ai/llms.txt)

## क्या Rust फ़ायदेमंद है?

कुछ भी पोर्ट करने से पहले एक असली रन मापें। `worth-it` उसे प्रोफ़ाइल करता है और अधिकतम सीमा के आधार पर जवाब देता है: अगर कोई फ़ंक्शन बिल्कुल भी समय न ले, तो पूरा रन ज़्यादा से ज़्यादा कितना तेज़ हो सकता है।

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

जब प्रोजेक्ट का अपना सारा कोड पोर्ट करके भी लक्ष्य तक नहीं पहुँचा जा सकता, तो यह **keep the original** (मूल को ही रखें) कहता है। token लागत हमारे रिकॉर्ड किए गए 32 एजेंट पोर्ट से निकाली गई है। [जवाब कैसे निकाला जाता है](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) इसी माप को रिकॉर्ड किए गए पोर्ट के आधार पर स्पीडअप की यथार्थवादी रेंज और हर योजना की token लागत व पास दर में बदलता है। सिर्फ़ ref, संख्याएँ और सार्वजनिक पैकेज नाम भेजे जाते हैं; फ़ंक्शन और फ़ाइलों के नाम आपके कंप्यूटर पर ही रहते हैं। [Rustify](https://github.com/erkamyaman/rustify) अपने Assess पेज से दोनों काम करता है।

गाइड (अंग्रेज़ी में): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [चरण दर चरण फिर से लिखना](https://rustanything.ai/docs/migrate/incremental-rewrite) · [लागत और गति](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl और अन्य से तुलना](https://rustanything.ai/docs/compare/overview)

## आज़माएँ

### क्या कोई पोर्ट जवाब रटकर पास हो सकता है?

Node.js 22.6+, Rust, Cargo, rustfmt और Clippy के साथ यह बिल्ट-इन प्रयोग चलाएँ। यह एक अस्थायी प्रोजेक्ट बनाता है।

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

v6.1.0 वाले हमारे रन में, पहले पोर्ट ने **35 रिकॉर्ड किए गए मान** अपने सोर्स में कॉपी कर लिए। gate ने इसे पकड़ लिया। सही पोर्ट पास हुआ। [टेस्ट देखें](../tests/selftest.rs)।

### अपने पोर्ट की गलती पकड़ें

एक TypeScript फ़ंक्शन जाँचता है कि किसी string में `@` है या नहीं। पहला Rust पोर्ट `starts_with` इस्तेमाल करता है। यह कंपाइल होता है और `"plain"` को सही तरह अस्वीकार करता है, लेकिन `"a@b"` से चूक जाता है।

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

एक लाइन बदलें और **वही रिकॉर्डिंग** फिर से चलाएँ।

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[उदाहरण शुरू से चलाएँ](examples/first-port.md), बिना एजेंट के। ऊपर के अंश दो रिकॉर्ड की गई कॉल और एक gate रन की 100 अतिरिक्त तुलनाएँ दिखाते हैं।

**पास होने का मतलब।** `diff` चुने गए नियमों के तहत पोर्ट की तुलना रिकॉर्डिंग से करता है। `gate` पास होने का मतलब है कि पोर्ट ने व्यवहार, बिल्ड गुणवत्ता और टेस्ट के लिए तय जाँचें पार कर लीं। जहाँ समर्थित है, `gate` नए इनपुट भी आज़माता है। रिपोर्ट में [स्वीकार किए गए अंतर, ज्ञात विफलताएँ और छोड़े गए इनपुट](how-it-works.md#what-loosens-a-verdict) देखें। पास होने पर इसकी पहली पंक्ति बताती है कि इन टेस्ट ने क्या नहीं दिखाया, जैसे कोई एरर पाथ जहाँ कोई रिकॉर्ड की गई कॉल नहीं पहुँची। जिन इनपुट का टेस्ट नहीं हुआ, वे अब भी अलग व्यवहार कर सकते हैं।

[देखें कि रिकॉर्डिंग से क्या छूट गया](verification-confidence.md), `rust-anything coverage rust/check-rs` से। सबूतों की समीक्षा के लिए `rust-anything confidence rust/check-rs` चलाएँ।

अपने प्रोजेक्ट के लिए, `rust-anything setup` आपका एजेंट जोड़ता है। उदाहरण के लिए, अगर आप `node bench.mjs` से बेंचमार्क करते हैं, तो `rust-anything go -- node bench.mjs` उस वर्कलोड को प्रोफ़ाइल करता है और पोर्टिंग का काम तैयार करता है। `--` से पहले `--agent codex` जोड़ें ताकि [पूरा वर्कफ़्लो चले](how-it-works.md#the-loop), जो समर्थित प्रोजेक्ट में कॉल करने वालों को Rust पर ले जा सकता है।

## कहाँ से शुरू करूँ?

| आपका सवाल | पहला कदम |
| --- | --- |
| क्या मेरे प्रोजेक्ट के लिए Rust फ़ायदेमंद है? | `rust-anything worth-it . -- <your workload>` चलाएँ। यह एक असली रन मापता है और बताता है कि मूल को कब रखना है। |
| कौन सा मॉड्यूल पहले ले जाऊँ? | `rust-anything analyze .` से मिली [माइग्रेशन योजना पढ़ें](how-it-works.md#reading-a-recommendation)। |
| क्या Rust लिखने से पहले शुरू कर सकता हूँ? | [लोकल HTTP ट्रैफ़िक कैप्चर करें](#पूरे-ऐप)। पूरे रिक्वेस्ट और रिस्पॉन्स सिर्फ़ सिंथेटिक डेटा के साथ सेव करें। |
| दोनों सर्वर ने 200 लौटाया। क्या रिस्पॉन्स बदला? | [बदला हुआ टाइटल replay में फ़ेल होते देखें](https://rustanything.ai/verify#replay), फिर [वही जाँच चलाएँ](../demo/real-world/json-server-rs/README.md#check-the-verifier)। |
| मूल पर अब भी कितना चल रहा है? | उसे हटाने से पहले [मैच की तुलना fallback से करें](#नतीजे)। |
| क्या Rust किसी टाइट लूप को तेज़ करेगा? | [भाषाओं की सीमा पार करने की लागत मापें](examples/three-rs/README.md#at-what-size-did-batching-pay-off)। |

## क्यों

ऊपर की दो कॉल ने TypeScript फ़ंक्शन की हर लाइन चलाई। `"a@b"` की जगह `"@ab"` रखें और गलत पोर्ट उसी लाइन कवरेज के साथ दोनों केस पास कर लेता है। माइग्रेशन का मुश्किल हिस्सा यह तय करना है कि **कौन सा व्यवहार वैसा ही रहना चाहिए**, और ऐसे इनपुट चुनना जो बदलाव को पकड़ लें।

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/hi-dark.svg">
    <img src="assets/how-it-works/hi-light.svg" width="880" alt="प्रोजेक्ट का विश्लेषण करें, मूल को रिकॉर्ड करें, एक यूनिट पोर्ट करें और नतीजा जाँचें">
  </picture>
</p>

## नतीजे

Rust का front door किसी रिक्वेस्ट को मूल प्रोग्राम पर वापस भेज सकता है। वह रिक्वेस्ट फिर भी रिकॉर्डिंग से मेल खा सकता है। **सिर्फ़ Rust** उन रन को गिनता है जो उस fallback के बिना पूरे हुए।

| प्रोजेक्ट | रिकॉर्ड किए गए मैच | सिर्फ़ Rust | मूल पर fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier ने बाइट-दर-बाइट एक जैसा आउटपुट दिया। ESLint stdout, stderr और exit code पर मेल खाया। json-server की अंतिम बाइनरी ने रिकॉर्ड किए गए सभी 514 HTTP रिक्वेस्ट Node के बिना सर्व किए।

बदला हुआ पोस्ट टाइटल अब भी 200 लौटाता रहा, और replay ने बॉडी को लाइन 4, कॉलम 17 पर चिह्नित किया। [फ़ेल हुआ replay और सुधार देखें](https://rustanything.ai/verify#replay)।

**गति वर्कलोड पर निर्भर करती है।** Prettier CLI ने रिपॉज़िटरी की 59 फ़ाइलों पर 3.63 s की तुलना में 0.20 s लिए (**18×**)। इस फ़ायदे का ज़्यादातर हिस्सा Node स्टार्टअप से बचने से आया। 2,360 फ़ाइलों पर एक अलग, वार्म-अप किए गए बेंचमार्क में प्रति फ़ाइल औसत (median) स्पीडअप लगभग **7×** था। 50 कनेक्शन के साथ, json-server ने एक रन में 19,700 की तुलना में 115,000 `GET /posts` रिक्वेस्ट प्रति सेकंड सर्व किए।

| लाइब्रेरी | मेल खाए / रिकॉर्ड किए गए | रन ने क्या दिखाया |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | बची हुई 467 कॉल में C का अपरिभाषित व्यवहार था। ड्राइवर ने उन्हें छोड़ दिया और अपनी पास गिनती में शामिल किया। |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 strings पर fuzzy search सभी कोर पर **32×** और एक कोर पर 5.3× तेज़ था। |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 strings के बैच को पार्स करना सभी कोर पर **18×** तेज़ था, शुरुआती ट्रांसफ़र समेत 3.4×। |
| [Three-rs math](case-studies.md#three-rs), [Thomas O’Neill](https://github.com/oneilltomhq) द्वारा | 4,812 / 4,812 | एक Apple M4 पर, कस्टम Rust बाइंडिंग ने प्रति कॉल एक कर्व पर 0/15 टाइमिंग जोड़ियों में, 20 पर 2/15 में और 50 पर 14/15 में JS को हराया। [सभी 150 जोड़ियाँ](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 964 और held-out इनपुट मेल खाए। एक नंबर मास्क प्रति कॉल **7.6×** तेज़ था। एक फ़ोन पैटर्न (0.52×) और `parseDate` (0.72×) JavaScript से धीमे थे। |

भाषाओं की सीमा पार करने की लागत मापने के लिए `bench` इस्तेमाल करें। छोटे फ़ंक्शन के लिए, कॉल को बैच करना एक कॉल की गति से ज़्यादा मायने रख सकता है। [पूरे रन, कमांड और सीमाएँ](real-world.md)

## यह कैसे काम करता है

एक यूनिट के लिए, `bridge` Rust crate और उसकी बाइंडिंग बनाता है। मूल पर `record` चलाएँ, `src/port.rs` लिखें, फिर `build`, `diff` और `gate` चलाएँ। कॉल करने वालों को सच में फ़ायदा होता है या नहीं, यह जाँचने के लिए `bench` इस्तेमाल करें। [कमांड क्रम से देखें](how-it-works.md#the-loop)।

<details>
<summary>माइग्रेशन चेकलिस्ट</summary>

1. **पहले मूल को रिकॉर्ड करें।** इंटीग्रेशन टेस्ट, golden फ़ाइलों या असली रिक्वेस्ट के साफ़ किए गए उदाहरणों से शुरू करें। जहाँ समर्थित हो, `record --from-tests` इस्तेमाल करें। विफलताएँ और [देखे जा सकने वाले साइड इफ़ेक्ट](how-it-works.md#what-a-call-is-compared-on) शामिल करें।
2. **एक बार में एक हिस्सा ले जाएँ।** ऐसा मॉड्यूल और उसके endpoint चुनें जिन्हें आप अलग से रोलबैक कर सकें। दोनों वर्ज़न चलते रहने दें। जहाँ समर्थित हो, `shadow` कॉल की तुलना करता है जबकि मूल अब भी जवाब देता है।
3. **इंटरफ़ेस को स्पष्ट बनाएँ।** भाषा बाइंडिंग, C ABI या रिक्वेस्ट और रिस्पॉन्स का साझा स्कीमा इस्तेमाल करें। मूल की रिकॉर्डिंग सत्यापित करने और वही केस बने हुए Rust बाइंडिंग से फिर चलाने के लिए [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) इस्तेमाल करें।
4. **दोहराए जाने वाले बदलाव ऑटोमेट करें।** symbols का नाम बदलने जैसे बार-बार होने वाले बदलावों के लिए, एक deterministic स्क्रिप्ट की एक बार समीक्षा करें, उसे fixtures पर टेस्ट करें और उसका आउटपुट CI में फिर चलाएँ। [प्रोजेक्ट नियम](how-it-works.md#port-rules) एजेंटों को राह दिखाते हैं। टेस्ट व्यवहार लागू करते हैं।
5. **तय करें कि AI कब इस्तेमाल करना है।** बाइंडिंग का काम एक जनरेटर को सौंपें। जब मदद मिले, तो एजेंट से अनजान कोड का ड्राफ़्ट लिखवाएँ या edge case सुझवाएँ। आप पोर्ट खुद लिख सकते हैं और हर जाँच बिना मॉडल के चला सकते हैं।
6. **रोलआउट से पहले समीक्षा करें।** जनरेट किया गया कोड, बिना कारण वाले अंतर और प्रस्तावित अपवाद किसी इंसान से जँचवाएँ। किसी सर्विस के लिए [रोलबैक टेस्ट करें](rollout.md#exercise-the-kill-switch-before-anything-moves), फिर अपने proxy से ट्रैफ़िक का छोटा हिस्सा Rust पर भेजें और नतीजों की तुलना करें।
7. **रिटायरमेंट की तारीख़ तय करें।** ज़िम्मेदार व्यक्ति का नाम तय करें और पुराने रास्ते को हटाने के लिए ज़रूरी सबूतों पर सहमति बनाएँ। cutover से पहले असली ट्रैफ़िक जाँचें, बचे हुए fallback सुलझाएँ और रोलबैक योजना की पुष्टि करें।

**किसी मौजूदा पोर्ट को अपग्रेड कर रहे हैं?** अगर पिछले gate ने सिर्फ़ `known-diffs.jsonl` की एंट्री की संख्या सेव की थी, तो उन एंट्री की एक बार समीक्षा करें। अगर आप उन्हें अब भी स्वीकार करते हैं, तो `gate` को उसके प्रिंट किए गए `--accept-known-diffs N` के साथ फिर से चलाएँ। समीक्षा किए गए अपवाद को बदलने के लिए अब नई समीक्षा चाहिए, भले ही संख्या वही रहे।

</details>

### पूरे ऐप

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="असली रिक्वेस्ट रिकॉर्ड करें, यूनिट को Rust पर ले जाएँ और मूल को हटाने से पहले बचे हुए fallback जाँचें">
  </picture>
</p>

**सिर्फ़ मूल सर्वर है?** Rust लिखने से पहले [लोकल HTTP ट्रैफ़िक कैप्चर करें](whole-apps.md#capture-http-traffic-from-one-server)। इससे समय, स्टेटस कोड और बॉडी का आकार रिकॉर्ड होता है। replay के लिए plaintext रिक्वेस्ट और रिस्पॉन्स सेव करने के लिए `--save-cases` सिर्फ़ सिंथेटिक टेस्ट डेटा के साथ जोड़ें।

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

किसी CLI या सर्वर के लिए, `app record` असली इंटरैक्शन कैप्चर करता है। जो साइड इफ़ेक्ट आपके लिए मायने रखते हैं उन्हें शामिल करें, जैसे [webhooks, मेल या डेटाबेस बदलाव](whole-apps.md#side-effects-email-webhooks-and-databases)। `app front-door` कुछ रिक्वेस्ट Rust से संभलवाता है और बाकी आगे भेज देता है। हर route को माइग्रेट करते समय मैच और fallback दोनों पर नज़र रखने के लिए `app replay` इस्तेमाल करें।

कमियाँ ढूँढने और प्रस्तावित छूटों की समीक्षा के लिए `rust-anything obligations . --check` चलाएँ। जब replay शून्य fallback के साथ पास हो जाए और हर यूनिट अपना gate पास कर ले, तब `app lift` एक स्वतंत्र Rust ऐप बना सकता है। [पूरे ऐप की गाइड](whole-apps.md) · [रोलआउट और रोलबैक](rollout.md) · [सत्यापन की सीमाएँ](how-it-works.md#what-it-cant-catch)

## केस स्टडी

- **[Three-rs](case-studies.md#three-rs)**: Three.js का एक Rust पोर्ट जिसकी लाइटें दोगुनी तेज़ी से चलती थीं। चार CPU वर्कलोड फिर से चलाए गए और मेल खाए; जानबूझकर रखा गया एक शॉर्टकट 4,308 जाँचें पास करता रहा, जब तक 504 नए इनपुट ने उसे पकड़ नहीं लिया।
- **[Anthropic ने यह कैसे किया](case-studies.md#how-anthropic-did-it)**: मॉडल को एक बार चलाएँ, उसका आउटपुट दोनों वर्ज़न पर फिर से चलाएँ। Messages API को Rust पर ले जाने के बाद प्रति रिक्वेस्ट लगभग 70% कम CPU।
- **[Shopify ने यह कैसे किया](case-studies.md#how-shopify-did-it)**: Storefront Renderer, Ruby से Rust तक लगभग 90 दिनों में, सेव किए गए उदाहरणों ने हर बदलाव को परखा। आधा CPU और आधा median रिस्पॉन्स टाइम।

## भाषाएँ

| भाषा | स्थिति | किस पर जाँचा गया |
| --- | --- | --- |
| TypeScript/JavaScript | सत्यापित | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | सत्यापित | CPython का `colorsys` (2,400/2,400 केस) |
| Go | सत्यापित | Go का `path` (2,642/2,642) |
| Ruby | सत्यापित | Ruby 3.3 का `shellwords` (1,617/1,617) |
| Java | सत्यापित | एक facade के पीछे JDK 21 (4,492/4,492) |
| C | सत्यापित | ffmpeg का libavutil, glibc |
| C# | सत्यापित | Google.Protobuf (2,941/2,941) |
| PHP | सत्यापित | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | परीक्षित | इस रिपॉज़िटरी के fixtures; एक TV पर Android, 291 में से 279 केस मेल खाए, 12 की जाँच अभी नहीं हुई |
| PowerShell | परीक्षित | इस रिपॉज़िटरी के fixtures |
| Swift | परीक्षित | इस रिपॉज़िटरी के fixtures |

**सत्यापित** का मतलब है किसी और के लिखे असली कोड पर शुरू से आख़िर तक पोर्ट किया गया; **परीक्षित** का मतलब है इस रिपॉज़िटरी के fixtures पर चलने वाले टेस्ट से कवर किया गया। हर रन, तारीख़ों और जाँच के तरीके के साथ: [STATUS.md](STATUS.md)।

## कमांड

<details>
<summary>कमांड रेफ़रेंस दिखाएँ</summary>

| कमांड | क्या करता है |
| --- | --- |
| `rust-anything go -- <workload>` | किसी वर्कलोड को प्रोफ़ाइल करता है और एक पोर्ट तैयार करता है। सत्यापन और बेंचमार्किंग तक एजेंट से चलवाने के लिए `--agent` जोड़ें। |
| `rust-anything worth-it <repo> -- <workload>` | क्या पोर्ट करना फ़ायदेमंद है? मापी गई अधिकतम सीमा, पोर्ट करने के लिए सबसे अच्छा फ़ंक्शन और token की अनुमानित लागत (`--target 1.5`) |
| `rust-anything projects <folder>` | किसी फ़ोल्डर के प्रोजेक्ट की सूची: भाषा, कितनी यूनिट पोर्ट करने योग्य दिखती हैं और सहेजे गए `worth-it` नतीजे (`--results`)। यह सिर्फ़ पढ़ता है, प्रोजेक्ट का कोई कोड नहीं चलाता |
| `rust-anything analyze <repo>` | प्राथमिकता के क्रम में माइग्रेशन योजना: यूनिट, तैयारी, जोखिम, निर्भरताएँ |
| `rust-anything profile <repo> -- <workload>` | असली वर्कलोड में कौन सा हिस्सा सबसे ज़्यादा समय लेता है, और क्या पोर्ट या बैच करना है |
| `rust-anything bridge <repo> <unit>` | एक यूनिट के लिए बाइंडिंग वाला Rust crate, स्टब `src/port.rs` में |
| `rust-anything record <crate>` | मूल कोड जो लौटाता है, फेंकता है और प्रिंट करता है उसे रिकॉर्ड करता है (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | क्लास जिस भी स्थिति तक पहुँचती है, हर एक अपने सबसे छोटे कॉल क्रम से (`--dot` ग्राफ़ बनाता है) |
| `rust-anything diff <crate>` | पोर्ट की तुलना रिकॉर्डिंग से करता है और अंतर दिखाता है |
| `rust-anything bench <crate> --batch-sweep <function>` | जनरेट किए गए JS/TS N-API बैच के लिए, सबसे छोटा टेस्ट किया गया आकार ढूँढता है जो JS से लगातार आगे रहे। [तरीका और सीमाएँ](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | रिकॉर्ड किए गए केस पर मूल कोड और Rust का समय मापता है, ब्रिज समेत; load average और Node वर्ज़न बताता है और दोनों में से कोई ठीक न हो तो चेतावनी देता है |
| `rust-anything fuzz <crate>` | दोनों तरफ़ नए इनपुट: जो रिकॉर्डिंग में नहीं आया |
| `rust-anything gate <crate>` | रिकॉर्डिंग, व्यवहार, बिल्ड, टेस्ट और समीक्षा के फ़ैसले जाँचता है |
| `rust-anything selftest` | एक अस्थायी फ़ोल्डर में गलत पोर्ट रखता है और जाँचता है कि `diff` और `gate` हर एक को अस्वीकार करें |
| `rust-anything enable` / `disable <crate>` | कॉल करने वालों को Rust पर ले जाता है, या वापस |
| `rust-anything report <crate>` | `REPORT.md` और pull request के लिए एक कार्ड |
| `rust-anything contract` | [मूल की रिकॉर्डिंग और बने हुए ब्रिज](how-it-works.md#check-one-boundary-in-two-jobs) को अलग-अलग जाँचता है |
| `rust-anything app inspect` | [ऑफ़लाइन HTTP trace](whole-apps.md#inspect-a-capture-offline) को स्टेटस, मेथड और लेटेंसी से फ़िल्टर करता है |
| `rust-anything app shadow-replay` | [रिकॉर्ड की गई dependency कॉल](shadow-replay.md) क्रम से फिर चलाता है और पहला मेल न खाने वाला बिंदु ढूँढता है। |
| `rust-anything app client-check` | सात ऑफ़लाइन टेस्ट योजनाओं के सामने [क्लाइंट का व्यवहार जाँचता है](shadow-replay.md#check-a-client-port)। |
| `rust-anything app shadow` | मूल के जवाब देते समय [एक route के हर N-वें read रिक्वेस्ट](whole-apps.md#shadow-live-traffic) की तुलना करता है |
| `rust-anything app capture` | एक लोकल सर्वर को trace करता है और चाहें तो replay के लिए HTTP केस सेव करता है |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | पूरी CLI या सर्वर पोर्ट करता है |
| `rust-anything app handoff <repo> --build <binary>` | जाँचता है कि ओरिजिनल और पोर्ट एक-दूसरे की फ़ाइलें पढ़ सकते हैं, रोलआउट से पहले और रोलबैक के लिए (CLI) |
| `rust-anything obligations <repo>` | मूल कोड क्या-क्या देता है, और `--check` के साथ `app lift` को अब भी क्या रोक रहा है |
| `rust-anything result <id>` | इतने बड़े नतीजे का हिस्सा पढ़ता है जो पूरा नहीं दिया जा सकता (`--detail summary` या `auto` उसे रखता है), JSON pointer, `--match` और पेजों से |
| `rust-anything rules <repo> --add "<rule>"` | आपका सुधारा हुआ व्यवहार, बाद के हर पोर्ट में रखा जाता है |
| `rust-anything map <repo>` | हर यूनिट, उसका crate, केस और आख़िरी diff |
| `rust-anything drift <crate>` | ओरिजिनल से हर रिकॉर्ड किया गया इनपुट दोबारा पूछता है और हर बदला हुआ जवाब दिखाता है: पुराना, नया और पोर्ट कौन सा देता है |
| `rust-anything cases <crate>` | हर फ़ंक्शन के लिए: केस, कितने केसों ने त्रुटि फेंकी, सबसे आम त्रुटियाँ; `--stats` हर आर्ग्युमेंट और परिणाम के मान-प्रकार जोड़ता है; `--minimize` उन केसों की सूची देता है जो कुछ नया नहीं जोड़ते |
| `rust-anything log <repo>` | हर चालू या बंद करना, हर wire, lift और gate नतीजा, `rust/audit.jsonl` से |
| `rust-anything setup` / `doctor` / `mcp` | एजेंटों के लिए इंस्टॉल, रनटाइम जाँच, MCP सर्वर |

</details>

## सुरक्षा और प्राइवेसी

रिकॉर्डिंग मूल कोड को सच में चलाती है। एक कॉपी पर काम करें, और सर्वर को टेस्ट डेटाबेस से जोड़ें।
`record --sandbox` और `app record --sandbox` इसे बिना नेटवर्क, रिपॉज़िटरी को सिर्फ़ पढ़ने लायक रखकर
और CPU की सीमा के साथ चलाते हैं (macOS पर sandbox-exec, Linux पर bubblewrap; `doctor` इसकी जाँच करता है)। macOS पर
मेमोरी की कोई सीमा नहीं है, और Linux वाला रास्ता अभी तक चलाया नहीं गया है (देखें [STATUS](STATUS.md))।

rust-anything आपकी मशीन पर चलता है। CLI, उसका लोकल MCP सर्वर और साथ आने वाली skill आपका कोड, रिकॉर्डिंग या नतीजे कहीं नहीं भेजते, कोई टेलीमेट्री इकट्ठा नहीं करते और किसी अकाउंट की ज़रूरत नहीं होती। नेटवर्क तक वही पहुँचता है जो आप या आपका एजेंट चलाते हैं: Cargo, आपके मूल प्रोग्राम को चाहिए वाले पैकेज मैनेजर, और RustSec डेटाबेस जब `gate` `cargo deny` या `cargo audit` चलाता है। विवरण: [प्राइवेसी](privacy.md)।

## कंसल्टिंग

किसी कोडबेस को Rust में ले जा रहे हैं? मैं Rust माइग्रेशन के लिए कंसल्टिंग देता हूँ: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## प्रायोजक

<p align="center">
  Türkiye 🇹🇷 में <a href="https://github.com/erkamyaman">erKam Yaman</a> द्वारा बनाया गया<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything मुफ़्त और ओपन सोर्स है। अगर यह आपके काम आता है, तो आपका प्रायोजन इसे आगे बढ़ाता है।
</p>

<p align="center"><sub>आपकी सुरक्षा सबसे पहले: प्रायोजकों को यहाँ एक लोगो और लिंक, और सोशल मीडिया पर एक शाउट-आउट मिलता है। न कोई पेड सिफ़ारिश, न थर्ड-पार्टी AI API रीसेलरों के लिए सेटअप गाइड, ताकि यहाँ कुछ भी आपके कोड, keys या डेटा को ऐसी जगह न ले जाए जिसे आपने नहीं चुना।</sub></p>

<p align="center"><sub><b>Rust Anything का कोई coin या token नहीं है।</b> जो भी ऐसा कुछ ऑफ़र करता है या बेचता है, उसका इस प्रोजेक्ट से या मुझसे कोई संबंध नहीं है, इसलिए इन नामों का इस्तेमाल करने वाली किसी भी संदिग्ध चीज़ पर भरोसा न करें।</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="कंपनी प्रायोजक: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="कंपनी प्रायोजक: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="प्रायोजक: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="स्पॉन्सर बनें"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">कंपनी के रूप में प्रायोजन, या कुछ और? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## लाइसेंस

[MIT](../LICENSE-MIT) के तहत लाइसेंस प्राप्त। © [Erkam Yaman](https://github.com/erkamyaman)। आपकी रिपॉज़िटरी में मौजूद पोर्ट और जनरेट किया गया कोड आपका है।

जब तक आप स्पष्ट रूप से कुछ और न कहें, rust-anything में शामिल करने के लिए आपके द्वारा जानबूझकर भेजा गया हर योगदान बिना किसी अतिरिक्त शर्त के MIT के तहत लाइसेंस होता है।

## समुदाय

### जुड़ें

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift पर रोज़ की Rust रैंकिंग" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift पर साप्ताहिक Rust रैंकिंग" width="250" height="55"/></a>
</p>

सवाल और विचार [Discord](https://discord.gg/FXhUEA8eBR) पर। बग और अनुरोध [issues](https://github.com/erkamyaman/rust-anything/issues) में।

हर योगदानकर्ता को अपनी भाषा में एक बैज और शेयर कार्ड मिलते हैं: [अपना ढूँढें](https://github.com/erkamyaman/rust-anything/discussions/1508)।

### कोई क्रिप्टो token नहीं

Rust Anything का कोई coin या token नहीं है और कभी नहीं होगा। इसके या मेरे नाम का इस्तेमाल करने वाला token हमारा नहीं है, इस प्रोजेक्ट के लिए पैसा नहीं लेता और इसे समर्थन नहीं मिला है। कृपया इसे न खरीदें।
