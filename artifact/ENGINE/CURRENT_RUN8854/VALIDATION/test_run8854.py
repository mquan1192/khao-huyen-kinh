import sys
from pathlib import Path
R=Path(__file__).resolve().parents[1];sys.path.insert(0,str(R/'ZIWEI'))
from sihua_evidence_gate import *
def test_01_secondary_register():assert may_register_reported_variant('SECONDARY_COMPARISON')
def test_02_secondary_no_history():assert not may_attribute_historical_work('SECONDARY_COMPARISON',True)
def test_03_received_no_history():assert not may_attribute_historical_work('RECEIVED_TEXT_TRANSCRIPTION',True)
def test_04_primary_tied():assert may_attribute_historical_work('PRIMARY_FACSIMILE',True)
def test_05_primary_untied():assert not may_attribute_historical_work('PRIMARY_FACSIMILE',False)
def test_06_geng_split():assert profile_state('陽武陰同','日武陰同')=='PROFILE_SPLIT'
def test_07_ren_split():assert profile_state('梁紫左武','梁紫府武')=='PROFILE_SPLIT'
def test_08_same():assert profile_state('廉破武陽','廉破武陽')=='RESOLVED_SAME_READING'
def test_09_no_default():assert universal_default(['陰同','同陰']) is None
def test_10_default():assert universal_default(['陰同','陰同'])=='陰同'
def test_11_geng_div():assert divergence_positions('陽武陰同','陽武同陰')==[2,3]
def test_12_ren_div():assert divergence_positions('梁紫左武','梁紫府武')==[2]
