from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42254/INTAKE/external_debt_intake_aa1.py';s=importlib.util.spec_from_file_location('aa1b',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
H='b'*64
def x(debt,cls='DIRECT_PRIMARY_FACSIMILE'): return {'debt_id':debt,'source_class':cls,'provenance':{'locator':'witness:1','content_hash':H}}
def test_01_six_debts(): assert len(M.KNOWN_DEBTS)==6
def test_02_trach_review(): assert M.intake(x('TRACH_NHAT_FULL_60_DAY_HOUR_TABLE'))['state']=='INTAKE_ACCEPTED_REVIEW_REQUIRED'
def test_03_sanhe_review_not_resolve(): assert M.intake(x('SAN_HE_EXECUTABLE_PROFILE'))['debt_state_after']=='PARTIAL_BOUNDED_CLASSIFIER_ONLY'
def test_04_xk_review_not_resolve(): assert M.intake(x('XUAN_KONG_EPOCH_FLYING_STAR'))['debt_state_after']=='PARTIAL_TEMPORAL_SEMANTICS_ONLY'
def test_05_jielan_review(): assert M.intake(x('JIELAN_1581_DIRECT_PRIMARY','DIRECT_REPOSITORY_BYTES'))['state']=='INTAKE_ACCEPTED_REVIEW_REQUIRED'
def test_06_dataset_review(): assert M.intake(x('REAL_IMMUTABLE_SEQUENCE_DATASET','REAL_IMMUTABLE_DATASET'))['state']=='INTAKE_ACCEPTED_REVIEW_REQUIRED'
def test_07_catalog_not_exec(): assert M.intake(x('CALENDAR_TABLE_BYTES','CATALOG_RECORD'))['state']=='INTAKE_INDEXED_NOT_EXECUTABLE'
def test_08_community_not_exec(): assert M.intake(x('CALENDAR_TABLE_BYTES','COMMUNITY_REPORT'))['state']=='INTAKE_INDEXED_NOT_EXECUTABLE'
def test_09_derivative_support_only(): assert M.intake(x('JIELAN_1581_DIRECT_PRIMARY','DERIVATIVE_FACSIMILE'))['state']=='INTAKE_ACCEPTED_SUPPORTING_EVIDENCE_ONLY'
def test_10_batch_zero_promotions(): assert M.batch_intake([x('CALENDAR_TABLE_BYTES'),x('REAL_IMMUTABLE_SEQUENCE_DATASET','REAL_IMMUTABLE_DATASET')])['auto_promotions']==0
