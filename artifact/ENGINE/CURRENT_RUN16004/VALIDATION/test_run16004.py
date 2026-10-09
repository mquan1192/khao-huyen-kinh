from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ZIWEI/jielan_access_gate_c31.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C31_ZIWEI_JIELAN_LOCATOR_V1.yaml').read_text())
def test_locator_is_access_restricted(): assert m.status({'holding_or_facsimile_locator':True})=='SOURCE_LOCATED_ACCESS_RESTRICTED'
def test_locator_does_not_promote(): assert not m.can_promote_operator({'holding_or_facsimile_locator':True})
def test_direct_page_packet_required(): assert m.can_promote_operator({'facsimile_page_bytes':b'x','page_locator':'p1','transcription':'x'})
def test_imprint_conflict_preserved(): assert m.preserve_imprint_variant('王氏洛川','王德川')['state']=='WITNESS_READING_CONFLICT'
def test_registry_no_rule_promotion(): assert d()['rule_body_promotion'] is False and len(d()['imprint_reading_conflict'])==2
