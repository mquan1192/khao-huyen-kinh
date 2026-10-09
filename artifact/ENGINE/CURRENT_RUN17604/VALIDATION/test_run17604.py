from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/research_interface_c36.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_historical_allowed(): assert m.qualify('HISTORICAL_RESEARCH')['status']=='RESEARCH_INTERFACE_ALLOWED'
def test_profile_computation_allowed(): assert m.qualify('PROFILE_SPECIFIC_COMPUTATION')['status']=='RESEARCH_INTERFACE_ALLOWED'
def test_predictive_engine_blocked(): assert m.qualify('PREDICTIVE_PRODUCTION_ENGINE')['status']=='PRODUCTION_OR_OVERCLAIM_BLOCKED'
def test_unknown_blocks(): assert m.qualify('MAGIC')['status']=='UNKNOWN_MODE_BLOCKED'
def test_candidate_status(): assert m.artifact_status()=='RESEARCH_DESIGN_CANDIDATE'
