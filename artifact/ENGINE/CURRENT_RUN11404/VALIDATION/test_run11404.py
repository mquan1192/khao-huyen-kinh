import sys,pathlib;from datetime import datetime,timedelta
sys.path.insert(0,str(pathlib.Path(__file__).parents[1]/'QIMEN'));import qimen_regime_evidence_v2 as m
T=datetime(2026,1,1,12)
def test_before(): assert m.temporal_relation(T,T+timedelta(hours=1))['traditional_label']=='超'
def test_after(): assert m.temporal_relation(T+timedelta(hours=1),T)['traditional_label']=='接'
def test_equal(): assert m.temporal_relation(T,T)['traditional_label']=='正授候選'
def test_bad_type(): assert m.temporal_relation('x',T)['status'].startswith('BLOCKED')
def test_fixed(): assert m.route('FIXED_5DAY')['historical_identity'] is False
def test_chao(): assert m.route('CHAOJIE_ZHIRUN',futou_time=T,solar_term_time=T+timedelta(hours=1))['relation']=='FUTOU_BEFORE_TERM'
def test_chaibu(): assert m.route('CHAIBU',futou_time=T+timedelta(hours=1),solar_term_time=T)['relation']=='TERM_BEFORE_FUTOU'
def test_missing(): assert m.route('CHAIBU')['status'].startswith('BLOCKED')
def test_unknown(): assert m.route('X')['status']=='BLOCKED_UNKNOWN_PROFILE'
def test_not_full(): assert m.route('CHAIBU',futou_time=T,solar_term_time=T)['full_ju_ready'] is False
def test_profiles(): assert len(m.PROFILES)==3
def test_label(): assert m.PROFILES['CHAIBU']=='拆局補局'
