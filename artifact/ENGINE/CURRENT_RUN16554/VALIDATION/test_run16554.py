from pathlib import Path
import importlib.util,yaml
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'DLR/bifa_51_52_c33.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def d():return yaml.safe_load((R/'REGISTRIES/C33_DLR_BIFA_51_52_V1.yaml').read_text())
def test_51_requires_xu_over_hai_and_initial_xu(): assert m.bifa51(heaven_over_earth={'亥':'戌'},initial_transmission='戌')['matched'] and not m.bifa51(heaven_over_earth={'亥':'戌'},initial_transmission='子')['matched']
def test_52_core_chen_over_yin(): assert m.bifa52(heaven_over_earth={'寅':'辰'})['matched']
def test_52_modifier_preserved(): assert m.bifa52(heaven_over_earth={'寅':'辰'},day_stem='甲')['stronger'] and not m.bifa52(heaven_over_earth={'寅':'辰'},day_stem='乙')['stronger']
def test_numbering_conflict_not_erased(): assert 'PRESERVE' in m.numbering_conflict_resolution() and 'duplicated 53' in d()['numbering_conflict']
def test_not_universal_100(): assert not m.universal_100_ready() and d()['universal_100'] is False
