from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12654/REGISTRIES/HISTORICAL_TABLE_EXTRACTION_LEDGER_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_zero_ready(): assert d()['full_year_ready']==0
def test_all_zero_rows(): assert all(x['machine_rows']==0 for x in d()['entries'].values())
def test_a1237_error_lineage(): assert 'copying errors' in d()['entries']['A1237']['quality_note']
def test_r2200_anomaly_preserved(): assert 'impossible month lengths' in d()['entries']['R2200']['quality_note']
