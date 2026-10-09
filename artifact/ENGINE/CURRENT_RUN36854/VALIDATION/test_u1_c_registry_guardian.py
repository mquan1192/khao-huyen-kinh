from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]
REG=yaml.safe_load((R/'CURRENT_RUN36854/REGISTRIES/LR_U_U1_CROSS_DOMAIN_ROBUSTNESS.yaml').read_text());CAP=yaml.safe_load((R/'CURRENT_RUN36854/REGISTRIES/CAPABILITY_MATRIX_V22_RUN36854.yaml').read_text());D=yaml.safe_load((R/'CURRENT_RUN36854/REGISTRIES/DEBT_REGISTRY_V22_RUN36854.yaml').read_text());BASE=yaml.safe_load((R/'CURRENT_RUN36854/META/FROZEN_BASE_RUN36554.yaml').read_text())
def test_01_base_safe(): assert BASE['state']=='HANDOFF_VERIFIED_SAFE' and BASE['lr_t']=='CLOSED_VERIFIED'
def test_02_six_debts(): assert D['unresolved_debt_count']==6 and D['resolved_debt_count']==0
def test_03_corruption_detection_active(): assert CAP['capabilities']['source_corruption_detection']['usable'] is True
def test_04_profile_detection_active(): assert CAP['capabilities']['profile_override_detection']['usable'] is True
def test_05_claim_firewall_active(): assert CAP['capabilities']['claim_boundary_firewall']['usable'] is True
def test_06_privacy_active(): assert CAP['capabilities']['privacy_probe']['usable'] is True
def test_07_empirical_sequence_blocked(): assert CAP['capabilities']['empirical_sequence']['usable'] is False
def test_08_no_vote_auto(): assert REG['hard_boundaries']['majority_vote'] is False and REG['hard_boundaries']['auto_execute'] is False
def test_09_no_release_promotion(): assert REG['hard_boundaries']['release'] is False and REG['hard_boundaries']['canonical_promotion'] is False
def test_10_next_u2(): assert REG['guardian_target']=='HANDOFF_REQUIRED' and REG['next_after_verified']=='LR_U_U2_RUN36855'
