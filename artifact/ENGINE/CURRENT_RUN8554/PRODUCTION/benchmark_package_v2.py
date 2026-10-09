import json,hashlib
REQUIRED_CASES={'null_random','injected_signal','regime_shift','chronology_leak_guard','symbolic_null'}
def case_hash(x):return hashlib.sha256(json.dumps(x,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def build_manifest(cases,runner):
 missing=REQUIRED_CASES-set(cases)
 if missing:raise ValueError('missing cases:'+','.join(sorted(missing)))
 if not runner.get('isolated_suite') or not runner.get('chronology_safe'):raise ValueError('runner contract')
 return {'schema':'2.0','runner':dict(runner),'cases':tuple({'name':k,'sha256':case_hash(cases[k])} for k in sorted(cases))}
def manifest_hash(m):return hashlib.sha256(json.dumps(m,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def result_summary(results):
 total=len(results);passed=sum(r.get('status')=='PASS' for r in results)
 return {'total':total,'passed':passed,'failed':total-passed,'status':'PASS' if total and passed==total else 'FAIL'}
def verify_expected_observable(case,actual):return actual==case.get('expected')
