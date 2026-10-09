from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1]
s=importlib.util.spec_from_file_location('g',R/'XJBF/factor_materialization_gate_c23.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d(): return yaml.safe_load((R/'REGISTRIES/FACTOR_REGISTRY_XJBF_V5_C23.yaml').read_text(encoding='utf-8'))
def test_coverage_128_129(): assert m.coverage()==(128,129)
def test_fushe_blocked(): assert m.state('伏社日')=='BLOCKED_BY_OPERATOR'
def test_explicit_alias(): assert d()['alias_materializations']['兵福']=='建'
def test_direct_provenance(): assert 'source' in d()['direct_materializations']['八風']
def test_no_empirical_promotion(): assert d()['canonical_promotion'] is False and d()['empirical_state']=='NO_RELIABLE_BASIS_NO_REAL_DATASET'
