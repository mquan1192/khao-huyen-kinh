# Ziwei Witness / Stemma Research — Run 4205–4254 Candidate

Status: NEW_KNOWLEDGE_CANDIDATE. Canonical hierarchy unchanged.

## 1. Material closures

### Jielan 1581 anchor strengthened
Shanghai Library ancient-book linked data records **《新刻纂集紫微斗數捷覽四卷》**, identifier **子4051**, as a **明萬曆九年 (1581) 金陵書坊王洛川刻本**, attributed to 陳摶 with 白玉蟾增輯. This is sufficient to treat 1581 as a strong bibliographic witness anchor. It is not yet a scan-verified operator witness in this runtime.

The printer-name field has variant readings in secondary/index sources (王洛川 / 王德川 / 玉洛川 / 王氏洛川). Registry preference is 王洛川 because the Shanghai Library linked-data record explicitly uses that form; variants remain open readings rather than silent corrections.

Holding-location claims remain unresolved in this batch. Secondary sources point to 安徽省博物館 and a practitioner source mentions 蘇州博物館. No direct holding statement was recovered from the primary Shanghai Library linked-data record, so no physical holding is canonized.

### Quanshu physical anchor strengthened
Japan National Archives Digital Archive directly catalogs **《新鋟希夷陳先生紫微斗數全書》**, call no. 子060-0001, former Momijiyama Bunko, **刊本:明**, 2冊, with 陳摶 / 潘希尹 attribution. This establishes a surviving Ming-print object without establishing an exact print year.

The attributed 1550 Luo Hongxian preface cannot be used as the physical print date. 2021 scholarship by Chen Chao-Yin concludes that the 《紫微斗數全書序》 attributed to 羅洪先 is not by Luo; exact composition/interpolation date remains open.

### Quanji repository conflict preserved
Toyo Bunko catalog directly records VII-3-157 items titled **《新刊希夷陳先生紫微斗數全集》** as 寫本 / 鈔本. Therefore secondary printer descriptions such as 金陵益軒唐謙梓 cannot be attached to these specific Toyo objects without physical collation.

## 2. Stemma status

No linear stemma is declared yet.

Current safest graph:

JIELAN_1581_KANBEN  ─┐
                     ├─ shared modern-familiar Ziwei computational complex (relationship unresolved)
QUANSHU_MING_KANBEN ─┤
                     └─ QUANJI received/manuscript witnesses (relationship unresolved)

DAOZANG_ZIWEI_1607 remains a separate computational family unless rule-level collation demonstrates a precise relation.

## 3. Rule-level conflict discovered

The 庚-year 四化 reading is not stable across accessible transcriptions/descriptions:
- Wikisource Quanshu transcription: 日武陰同.
- facsimile publisher description of older 文光堂 woodblock: 日武同陰, explicitly presented as correcting 日武陰同.
- Shidian transcription: 日武同相.

These cannot be majority-voted. Each is a separate reading/profile candidate until scan collation.

## 4. Consequences for implementation

1. `ZIWEI_WITNESS_PROFILE` created.
2. `ZIWEI_OPERATOR_COLLATION_V1` created.
3. No universal `ZIWEI_DEFAULT_SIHUA` is permitted.
4. Jielan is used as bibliographic/stemma anchor, but technical operators remain LOCATOR_ONLY unless a passage transcription/scan is acquired.
5. Quanshu digital transcriptions may support provisional executable profiles, with `scan_verified=false` propagated to output.
6. Complete-chart golden tests remain blocked until Ziwei placement tables and profile forks are closed.

## 5. NEW_KNOWLEDGE_CANDIDATE

- `ZIWEI_JIELAN_1581_SHL_BIB_ANCHOR`
- `ZIWEI_QUANSHU_NAJ_MING_PHYSICAL_ANCHOR`
- `ZIWEI_QUANJI_TOYO_MANUSCRIPT_OBJECT_SPLIT`
- `ZIWEI_SIHUA_GENG_MULTI_READING_CONFLICT`
- `ZIWEI_NO_UNIVERSAL_SIHUA_DEFAULT`

## 6. Still open

- exact Jielan holding and direct scan access;
- exact Quanshu print shop / print year for National Archives object;
- physical collation of 四化 in Jielan, National Archives Quanshu, Toyo Quanji;
- exact relation among Jielan / Quanshu / Quanji;
- Ziwei seed table collation across witnesses;
- leap-month behavior outside Quanshu transcription.
