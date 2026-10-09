from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12454/REGISTRIES/DLR_C19_SOURCE_RECOVERY_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_facsimile_recovered(): assert d()['witnesses']['JINGYOU_LIUREN_SHENDING_JING']['facsimile_available'] is True
def test_jingyou_identity_not_invented(): assert d()['witnesses']['JINGYOU_LIUREN_SHENDING_JING']['shehai_algorithmic_identity']=='REQUIRES_PAGE_LEVEL_TRANSCRIPTION'
def test_bifa_numbered_source_exists(): assert '畢法賦_100_numbered_entries_and_commentary_available' in d()['witnesses']['LIUREN_DAQUAN']['juan11']['recovered']
def test_operators_stay_partial(): assert d()['witnesses']['coverage']['full_100bifa_operators']=='PARTIAL'
