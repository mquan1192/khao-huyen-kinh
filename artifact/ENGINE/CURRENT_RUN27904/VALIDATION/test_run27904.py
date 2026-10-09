from pathlib import Path
import yaml
B=Path(__file__).resolve().parents[2]
D=yaml.safe_load((B/'CURRENT_RUN27904/REGISTRIES/K2_BAZI_TIMING_SOURCE_V1.yaml').read_text())
def test_profiles(): assert len(D['profiles'])==2
def test_yuanhai(): assert 'YUANHAI_DAYUN_START_K2' in D['profiles']
def test_zhenquan(): assert 'ZIPING_ZHENQUAN_XINGYUN_K2' in D['profiles']
def test_boundary(): assert 'NOT_EMPIRICAL' in D['claim_boundary']
def test_work_names(): assert D['profiles']['YUANHAI_DAYUN_START_K2']['work']=='淵海子平'
