import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6254'/'PRODUCTION'));from production_gate import *
def good(**kw):
 d=dict(versioned_job_schema=True,validated_dataset_snapshot=True,atomic_persistence=True,migration_registry=True,audit_report=True,benchmark_bundle=True,full_regression_pass=True,empirical_qualification=False);d.update(kw);return d
def test_01_close(): assert production_gate(good())['status']=='PRODUCTION_SUBSTRATE_CLOSED_CANDIDATE'
def test_02_no_empirical(): assert not production_gate(good())['empirical_claim']
def test_03_empirical(): assert production_gate(good(empirical_qualification=True))['empirical_claim']
def test_04_schema_block(): assert 'versioned_job_schema' in production_gate(good(versioned_job_schema=False))['blockers']
def test_05_data_block(): assert 'validated_dataset_snapshot' in production_gate(good(validated_dataset_snapshot=False))['blockers']
def test_06_persist_block(): assert 'atomic_persistence' in production_gate(good(atomic_persistence=False))['blockers']
def test_07_migrate_block(): assert 'migration_registry' in production_gate(good(migration_registry=False))['blockers']
def test_08_audit_block(): assert 'audit_report' in production_gate(good(audit_report=False))['blockers']
def test_09_bench_block(): assert 'benchmark_bundle' in production_gate(good(benchmark_bundle=False))['blockers']
def test_10_test_block(): assert 'full_regression_pass' in production_gate(good(full_regression_pass=False))['blockers']
def test_11_mode_research(): assert operational_mode(good())=='RESEARCH_OPERATIONAL'
def test_12_mode_empirical(): assert operational_mode(good(empirical_qualification=True))=='EMPIRICALLY_QUALIFIED_OPERATIONAL'
def test_13_mode_blocked(): assert operational_mode(good(full_regression_pass=False))=='BLOCKED'
def test_14_multiple_blockers(): assert len(production_gate(good(audit_report=False,benchmark_bundle=False))['blockers'])==2
