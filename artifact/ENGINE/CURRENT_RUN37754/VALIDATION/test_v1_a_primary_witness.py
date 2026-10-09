from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
s=importlib.util.spec_from_file_location('v1a',R/'CURRENT_RUN37754/SOURCE_EVIDENCE/primary_witness_v1.py');M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
def test_01_56523_metadata(): x=M.witness('CADAL06056523'); assert x['metadata_page_verified'] is True
def test_02_56523_pages(): assert M.witness('CADAL06056523')['pages']==159
def test_03_56523_sha1(): assert len(M.witness('CADAL06056523')['sha1'])==40
def test_04_56523_public_domain(): assert M.witness('CADAL06056523')['public_domain'] is True
def test_05_67698_route(): assert M.witness('CADAL06067698')['independent_scan_route'] is True
def test_06_67698_pages(): assert M.witness('CADAL06067698')['pages']==189
def test_07_wikisource_not_facsimile(): assert M.witness('WIKISOURCE_VOL32')['facsimile_verified'] is False
def test_08_ctext_is_ocr(): assert M.witness('CTEXT_892264')['class']=='AUTOMATIC_OCR_DRAFT'
def test_09_ocr_not_authoritative(): assert M.witness('CTEXT_892264')['authoritative_for_exact_glyph'] is False
def test_10_no_direct_anomaly_page_claim(): assert M.witness('CADAL06067698')['exact_anomaly_page_read_in_v1'] is False
