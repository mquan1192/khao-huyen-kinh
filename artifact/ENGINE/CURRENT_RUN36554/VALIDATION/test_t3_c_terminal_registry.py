from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[2]
def load():
 s=importlib.util.spec_from_file_location('t3c',R/'CURRENT_RUN36554/QUALIFICATION/operator_materialization_qualifier_t3.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
M=load();REG=yaml.safe_load((R/'CURRENT_RUN36554/REGISTRIES/LR_T_T3_TERMINAL_QUALIFICATION.yaml').read_text());D=yaml.safe_load((R/'CURRENT_RUN36554/REGISTRIES/DEBT_REGISTRY_V21_RUN36554.yaml').read_text());CAP=yaml.safe_load((R/'CURRENT_RUN36554/REGISTRIES/CAPABILITY_MATRIX_V21_RUN36554.yaml').read_text())
def test_01_six_debts(): assert D['unresolved_debt_count']==6 and D['resolved_debt_count']==0
def test_02_gateway_usable(): assert CAP['capabilities']['source_backed_operator_gateway']['usable'] is True
def test_03_bridge_usable(): assert CAP['capabilities']['consultation_bridge']['usable'] is True
def test_04_sanhe_full_blocked(): assert CAP['capabilities']['san_he_full_advisory']['usable'] is False
def test_05_xk_router_blocked(): assert CAP['capabilities']['xuan_kong_year_router']['usable'] is False
def test_06_hour_full_blocked(): assert CAP['capabilities']['trach_nhat_full_60_day_table']['usable'] is False
def test_07_sequence_empirical_blocked(): assert CAP['capabilities']['sequence_empirical']['usable'] is False
def test_08_terminal_summary_debts(): assert M.terminal_summary()['unresolved_debt_count']==6
def test_09_no_release_promotion(): s=M.terminal_summary();assert s['release'] is False and s['canonical_promotion'] is False
def test_10_next_lr_u_after_guardian(): assert REG['guardian_target']=='HANDOFF_REQUIRED' and REG['next_after_verified']=='LR_U_U1_RUN36555'
