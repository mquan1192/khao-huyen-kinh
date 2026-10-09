from pathlib import Path
import importlib.util
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'CURRENT_RUN42254/INTAKE/external_debt_intake_aa1.py';s=importlib.util.spec_from_file_location('aa1a',P);M=importlib.util.module_from_spec(s);s.loader.exec_module(M)
H='a'*64
def c(**kw):
 x={'debt_id':'CALENDAR_TABLE_BYTES','source_class':'DIRECT_REPOSITORY_BYTES','provenance':{'locator':'repo:item','content_hash':H}};x.update(kw);return x
def test_01_direct_review(): assert M.intake(c())['state']=='INTAKE_ACCEPTED_REVIEW_REQUIRED'
def test_02_no_auto(): assert M.intake(c())['auto_promoted'] is False
def test_03_no_operator(): assert M.intake(c())['operator_enabled'] is False
def test_04_state_unchanged():
 r=M.intake(c());assert r['debt_state_before']==r['debt_state_after']=='BLOCKED_EXTERNAL_EVIDENCE'
def test_05_unknown_debt(): assert M.intake(c(debt_id='NOPE'))['state']=='INTAKE_REJECTED'
def test_06_bad_class(): assert M.intake(c(source_class='MAGIC'))['state']=='INTAKE_REJECTED'
def test_07_missing_locator(): assert M.intake(c(provenance={'content_hash':H}))['state']=='INTAKE_REJECTED'
def test_08_bad_hash(): assert M.intake(c(provenance={'locator':'x','content_hash':'bad'}))['state']=='INTAKE_REJECTED'
def test_09_deterministic_fingerprint(): assert M.intake(c())['candidate_fingerprint']==M.intake(c())['candidate_fingerprint']
def test_10_input_not_mutated():
 x=c();before=repr(x);M.intake(x);assert repr(x)==before
