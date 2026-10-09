from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('s3',R/'CURRENT_RUN35654/SOURCE_EVIDENCE/fengshui_profile_recovery_s3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load(); L=yaml.safe_load((R/'CURRENT_RUN35654/SOURCE_EVIDENCE/S3_FENGSHUI_WITNESS_PROFILE_LEDGER.yaml').read_text())
def test_01_siku_four_groups(): assert len(L['san_he']['siku_qingnang_tiyao']['observations']['four_trine_groups'])==4
def test_02_siku_48_stated(): assert L['san_he']['siku_qingnang_tiyao']['observations']['forty_eight_layouts_stated'] is True
def test_03_classifier_wood(): assert E.sanhe_classify('甲','卯')['group']=='WOOD'
def test_04_classifier_fire(): assert E.sanhe_classify('丙','午')['group']=='FIRE'
def test_05_rotation_yang_left(): assert E.sanhe_classify('壬','子')['rotation']=='LEFT'
def test_06_rotation_yin_right(): assert E.sanhe_classify('癸','子')['rotation']=='RIGHT'
def test_07_bad_branch_fail_closed(): assert E.sanhe_classify('甲','A')['state']=='BLOCKED_UNSUPPORTED_BRANCH'
def test_08_facing_review_required(): assert E.sanhe_advisory_gate('SET_FACING')['state']=='REVIEW_REQUIRED_PROFILE_CONFLICT'
def test_09_no_majority_vote(): assert E.sanhe_advisory_gate('SET_FACING')['majority_vote'] is False
def test_10_bounded_not_advisory(): assert E.sanhe_classify('甲','亥')['advisory_executable'] is False
