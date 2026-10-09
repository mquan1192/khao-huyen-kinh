from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parents[1]/'BAZI/dayun_liunian_overlay_k2.py';s=importlib.util.spec_from_file_location('k2ov',P);m=importlib.util.module_from_spec(s);sys.modules['k2ov']=m;s.loader.exec_module(m)
G={'state':'SUPPORTS_NATAL_FAVORABLE'};B={'state':'ACTIVATES_NATAL_UNFAVORABLE'}
def test_good(): assert m.overlay(G,G)['state']=='COMPOUND_SUPPORT_SIGNAL'
def test_bad(): assert m.overlay(B,B)['state']=='COMPOUND_ADVERSE_SIGNAL'
def test_mixed(): assert m.overlay(G,B)['state']=='MIXED_TIMING_SIGNAL'
def test_not_event(): assert m.overlay(G,G)['deterministic_event'] is False
def test_no_prob(): assert m.overlay(G,G)['probability'] is None
