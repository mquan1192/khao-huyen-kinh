from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/release_freeze.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_freeze_candidate(): assert m.qualify()['status']=='RELEASE_FREEZE_CANDIDATE'
def test_material_defect_blocks(): assert m.qualify(material_defects=1)['status']=='SOAK_BLOCKED'
def test_feature_creep_blocks(): assert m.qualify(feature_creep=1)['status']=='SOAK_BLOCKED'
def test_rc2_not_needed(): assert m.qualify()['rc2_required'] is False
def test_keep_rc1(): assert m.version_path()=='KEEP_RC1_NO_RC2_REQUIRED'
