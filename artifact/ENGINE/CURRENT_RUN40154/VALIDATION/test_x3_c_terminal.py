from pathlib import Path
import yaml
ROOT=Path(__file__).resolve().parents[2]
def y(p): return yaml.safe_load((ROOT/p).read_text(encoding='utf-8'))
def test_01_phase(): assert y('CURRENT_RUN40154/REGISTRIES/GRAND_QUALIFICATION_IX.yaml')['phase']=='LR_X_X3_GRAND_QUALIFICATION_IX'
def test_02_approval_required(): assert y('CURRENT_RUN40154/REGISTRIES/GRAND_QUALIFICATION_IX.yaml')['requires_explicit_user_release_approval']
def test_03_release_none(): assert y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')['release_action']=='NONE'
def test_04_bounded_scope(): assert y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')['release_scope']=='BOUNDED'
def test_05_six_scoped(): assert y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')['six_external_debts_scoped_out']
def test_06_empirical_blocked(): assert y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')['empirical_claims']=='BLOCKED_NO_REAL_DATASET'
def test_07_frozen_next(): assert y('CURRENT_RUN40154/META/FROZEN_CHECKPOINT_RUN40154.yaml')['run40155_at_freeze']=='UNOPENED'
def test_08_no_next_horizon(): assert y('CURRENT_RUN40154/META/FROZEN_CHECKPOINT_RUN40154.yaml')['next_horizon_approved_at_freeze'] is False
def test_09_canonical_false(): assert y('CURRENT_RUN40154/REGISTRIES/GRAND_QUALIFICATION_IX.yaml')['canonical_promotion'] is False
def test_10_rc_version_suggested(): assert y('CURRENT_RUN40154/REGISTRIES/RELEASE_READINESS_RUN40154.yaml')['suggested_rc_version']=='V0.25.0-RC1'
