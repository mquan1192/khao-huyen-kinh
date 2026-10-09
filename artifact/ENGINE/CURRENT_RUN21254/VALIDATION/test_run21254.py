from pathlib import Path
import importlib.util,json,yaml
R=Path(__file__).resolve().parents[1];A=R.parent
s=importlib.util.spec_from_file_location('q',R/'RELEASE/final_qualifier_v1.py');q=importlib.util.module_from_spec(s);s.loader.exec_module(q)
G={k:True for k in q.REQUIRED_GATES}

def test_01_release_verified(): assert q.qualify(gates=G,user_release_approved=True)['state']=='STANDALONE_RESEARCH_RELEASE_VERIFIED'
def test_02_candidate_without_approval(): assert q.qualify(gates=G)['state']=='RELEASE_CANDIDATE_VERIFIED'
def test_03_p0_blocks(): assert q.qualify(gates=G,p0=1)['state'].startswith('RELEASE_BLOCKED')
def test_04_p1_blocks(): assert q.qualify(gates=G,enabled_p1=1)['state'].startswith('RELEASE_BLOCKED')
def test_05_feature_creep_blocks(): assert 'FEATURE_CREEP' in q.qualify(gates=G,feature_creep=True)['blockers']
def test_06_canonical_promotion_blocks(): assert 'CANONICAL_PROMOTION_OUT_OF_SCOPE' in q.qualify(gates=G,canonical_promotion=True)['blockers']
def test_07_predictive_claim_blocks(): assert 'PREDICTIVE_CLAIM_FORBIDDEN' in q.qualify(gates=G,predictive_claim=True)['blockers']
def test_08_missing_gate_blocks():
 g=dict(G);g['checksum']=False;assert 'GATE_FAIL:checksum' in q.qualify(gates=g)['blockers']
def test_09_scope_count(): assert len(q.release_scope())==8
def test_10_calendar_disabled_scope(): assert q.disabled_scope()==('historical_vietnam_calendar',)
def test_11_final_manifest_version(): assert json.loads((A/'RELEASE/V1_0_0_FINAL/RELEASE_MANIFEST.json').read_text())['version']=='1.0.0'
def test_12_final_manifest_state(): assert json.loads((A/'RELEASE/V1_0_0_FINAL/RELEASE_MANIFEST.json').read_text())['release_state']=='STANDALONE_RESEARCH_RELEASE_VERIFIED'
def test_13_no_canonical(): assert json.loads((A/'RELEASE/V1_0_0_FINAL/RELEASE_MANIFEST.json').read_text())['canonical_promotion'] is False
def test_14_no_predictive(): assert json.loads((A/'RELEASE/V1_0_0_FINAL/RELEASE_MANIFEST.json').read_text())['predictive_claim'] is False
def test_15_user_release_approved(): assert json.loads((A/'RELEASE/V1_0_0_FINAL/RELEASE_MANIFEST.json').read_text())['user_release_approved'] is True
def test_16_pointer_final(): assert yaml.safe_load((A/'RELEASE/CURRENT_RELEASE_POINTER.yaml').read_text())['state']=='STANDALONE_RESEARCH_RELEASE_VERIFIED'
def test_17_calendar_disabled(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['historical_vietnam_calendar']['enabled'] is False
def test_18_dlr_expanded(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['dlr']['release_qualified_named_predicates']==8
def test_19_dlr_not_full64(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['dlr']['complete_64ke'] is False
def test_20_taiyi_not_full(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['taiyi']['full_engine'] is False
def test_21_xjbf_honest(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['xjbf']['universal_operator_claim'] is False
def test_22_empirical_honest(): assert yaml.safe_load((A/'RELEASE/V1_0_0_FINAL/CAPABILITY_MATRIX.yaml').read_text())['empirical']['predictive_claim_allowed'] is False
def test_23_final_debt_nonblocking(): assert yaml.safe_load((R/'REGISTRIES/FINAL_RELEASE_DEBT_RUN21254.yaml').read_text())['release_blocking_debt']==[]
def test_24_conflict_policy(): assert yaml.safe_load((R/'REGISTRIES/FINAL_RELEASE_CONFLICTS_RUN21254.yaml').read_text())['resolution_policy']=='PRESERVE_PROFILE_SPLIT_AND_FAIL_CLOSED'
def test_25_lr_a_registry_exists(): assert (A/'CURRENT_RUN20054/REGISTRIES/LR_A_DLR_TAIYI_RELEASE_CLOSURE.yaml').is_file()
def test_26_lr_b_registry_exists(): assert (A/'CURRENT_RUN20654/REGISTRIES/LR_B_EVIDENCE_BOUNDARY_CLOSURE.yaml').is_file()
def test_27_plan_exists(): assert (A/'HANDOFF/LONG_RUN_PLAN_RUN19455_21254_RELEASE_CLOSURE.md').is_file()
def test_28_rc1_rollback_kept(): assert (A/'RELEASE/BUILD_IDENTITY_V0.9.0_RC1.yaml').is_file()
def test_29_candidate_kept(): assert (A/'RELEASE/V1_0_0/RELEASE_MANIFEST.json').is_file()
def test_30_contract_still_v1(): assert yaml.safe_load((A/'RELEASE/COMPATIBILITY.yaml').read_text())['public_contract']=='1.0'
