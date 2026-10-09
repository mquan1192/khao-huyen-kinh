from pathlib import Path
import yaml
P=Path(__file__).resolve().parents[1]/'REGISTRIES/C23_CAPABILITY_DEBT_MATRIX_V1.yaml'
def d():return yaml.safe_load(P.read_text(encoding='utf-8'))
def test_qizheng_partial_profile_specific(): assert d()['Qizheng']['state']=='PARTIAL_PROFILE_SPECIFIC'
def test_xjbf_coverage_and_blocker(): assert d()['XJBF']['coverage']=='128/129' and '伏社日_OPERATOR' in d()['XJBF']['blocked']
def test_fengshui_no_generic(): assert d()['FengShui']['generic_engine'] is False
def test_guardian_checkpoint_due(): assert d()['guardian']=='CHECKPOINT_DUE'
def test_next_run(): assert d()['next_run']==13755 and d()['canonical_promotion'] is False
