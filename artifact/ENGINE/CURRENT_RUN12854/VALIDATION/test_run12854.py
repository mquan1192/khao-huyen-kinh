from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12854/REGISTRIES/C20_HISTORICAL_CALENDAR_CAPABILITY_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_outcome_b(): assert d()['qualification_outcome']=='B_EXACT_TABLE_EXTRACTION_BACKLOG'
def test_not_ready(): assert d()['full_year_ready']==0
def test_table_blocked(): assert d()['capability_state']=='BLOCKED_BY_TABLE'
def test_next(): assert d()['next_run']==12855
