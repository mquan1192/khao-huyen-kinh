from pathlib import Path
import importlib.util, yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s1ev',R/'CURRENT_RUN35054/SOURCE_EVIDENCE/evidence_recovery_s1.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load(); SRC=yaml.safe_load((R/'CURRENT_RUN35054/SOURCE_EVIDENCE/S1_PUBLIC_SOURCE_EVIDENCE.yaml').read_text())
def test_01_transcription_section_present(): assert SRC['sources']['trach_nhat_vol32']['transcription_coverage']=='BROAD_SECTION_TRANSCRIPTION_PRESENT'
def test_02_section_start_anchor(): assert SRC['sources']['trach_nhat_vol32']['section_start_anchor']=='甲子日十二時'
def test_03_section_end_anchor(): assert SRC['sources']['trach_nhat_vol32']['section_end_anchor']=='癸亥日十二時'
def test_04_two_anomalies_preserved(): assert len(SRC['sources']['trach_nhat_vol32']['anomalies_preserved'])==2
def test_05_jihai_not_autocorrected(): assert SRC['sources']['trach_nhat_vol32']['anomalies_preserved'][0]['auto_correct'] is False
def test_06_renzi_not_autoinserted(): assert SRC['sources']['trach_nhat_vol32']['anomalies_preserved'][1]['auto_insert'] is False
def test_07_no_facsimile_promotion_yet(): assert E.trach_nhat_status()['full_table_executable'] is False
def test_08_no_interpolation(): assert E.trach_nhat_status()['interpolation_allowed'] is False
def test_09_even_facsimile_flag_needs_anomaly_resolution(): assert E.trach_nhat_status(facsimile_qa=True)['full_table_executable'] is False
def test_10_full_verification_requires_both_anomalies_resolved():
 o=E.trach_nhat_status(facsimile_qa=True, anomaly_resolution={'HEADING_JIHAI_SUSPECT':True,'HEADING_RENZI_MISSING':True}); assert o['full_table_executable'] is True
