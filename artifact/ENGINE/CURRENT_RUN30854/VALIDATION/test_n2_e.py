from pathlib import Path
import yaml
d=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'UNIFIED_COUNTERMEASURE_N2.yaml').read_text())
def test_gate(): assert d['capabilities']['action_evidence_gate']=='READY'
def test_risk(): assert d['capabilities']['risk_invalidation_fallback']=='READY'
def test_vote(): assert d['policy']['majority_vote'] is False
def test_guarantee(): assert d['policy']['guaranteed_outcomes'] is False
def test_defer(): assert d['policy']['irreversible_action_on_unresolved_conflict']=='DEFER'
