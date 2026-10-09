import yaml,pathlib
P=pathlib.Path(__file__).parents[1]/'REGISTRIES'/'XJBF_FACTOR_DEBT_INVENTORY_C17_V1.yaml'
d=yaml.safe_load(P.read_text(encoding='utf-8'))
def test_total(): assert d['baseline_unresolved']==54
def test_base(): assert d['baseline_materialized']==75
def test_candidates(): assert d['source_rule_extracted_count']==30
def test_remaining(): assert d['preserved_unresolved_count']==24
def test_partition(): assert d['source_rule_extracted_count']+d['preserved_unresolved_count']==54
def test_bingji(): assert '兵吉' in d['source_rule_extracted_candidates']
def test_bingbao_unresolved(): assert '兵寶' in d['preserved_unresolved_after_candidate_materialization']
def test_buming_unresolved(): assert '不將' in d['preserved_unresolved_after_candidate_materialization']
def test_mingfei(): assert '鳴吠' in d['source_rule_extracted_candidates']
def test_no_empirical(): assert any('empirical' in x.lower() for x in d['policy'])
def test_yiji_guard(): assert any('宜忌' in x for x in d['policy'])
def test_unique(): assert len(set(d['source_rule_extracted_candidates']))==30
