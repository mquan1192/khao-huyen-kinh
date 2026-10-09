import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'BAZI'/'month_command_e2.py';s=importlib.util.spec_from_file_location('mc',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_officer_support(): assert m.assess('正官',['正財'])['state']=='FORMATION_SUPPORTED'
def test_officer_injury(): assert m.assess('正官',['傷官'])['state']=='FAILURE_RISK'
def test_wealth_food(): assert m.assess('正財',['食神'])['state']=='FORMATION_SUPPORTED'
def test_kill_control(): assert m.assess('七殺',['食神'])['state']=='FORMATION_SUPPORTED'
def test_mixed_not_silently_resolved(): assert m.assess('正官',['傷官','正印'])['state']=='MIXED_REQUIRES_RESCUE_ANALYSIS'
