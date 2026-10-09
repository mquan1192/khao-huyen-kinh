from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s2',R/'CURRENT_RUN35354/SOURCE_EVIDENCE/source_qa_s2.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load();L=yaml.safe_load((R/'CURRENT_RUN35354/SOURCE_EVIDENCE/S2_FACSIMILE_QA_LEDGER.yaml').read_text())
def test_01_primary_scan_public_domain(): assert L['trach_nhat_vol32']['primary_scan_locator']['public_domain'] is True
def test_02_independent_scan_present(): assert 'CADAL06067698' in L['trach_nhat_vol32']['independent_scan_locator']['file']
def test_03_ocr_not_authoritative(): assert L['trach_nhat_vol32']['scan_ocr_crosscheck']['state']=='OCR_DRAFT_NOT_AUTHORITATIVE'
def test_04_jihai_transcripts_disagree(): assert L['trach_nhat_vol32']['anomaly_ledger']['HEADING_JIHAI_SUSPECT']['wikisource_observed']!=L['trach_nhat_vol32']['anomaly_ledger']['HEADING_JIHAI_SUSPECT']['ctext_ocr_observed']
def test_05_jihai_unresolved_without_image(): assert E.resolve_heading(transcript_variants=('巳亥','已亥'))['resolved'] is False
def test_06_transcript_majority_cannot_resolve(): assert E.resolve_heading(transcript_variants=('己亥','己亥','巳亥'))['resolved'] is False
def test_07_image_plus_exact_glyph_can_resolve(): assert E.resolve_heading(image_verified=True,exact_glyph='己亥',transcript_variants=('巳亥','已亥'))['resolved'] is True
def test_08_renzi_unresolved(): assert L['trach_nhat_vol32']['anomaly_ledger']['HEADING_RENZI_MISSING']['resolved_value'] is None
def test_09_full_table_stays_closed(): assert E.full_table_gate()['ready'] is False
def test_10_no_interpolation(): assert E.full_table_gate()['interpolate'] is False
