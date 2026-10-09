from pathlib import Path
import yaml
R=Path(__file__).resolve().parents[2]/'CURRENT_RUN12804/REGISTRIES/HISTORICAL_CALENDAR_CROSS_WITNESS_V1.yaml'
def d(): return yaml.safe_load(R.read_text(encoding='utf-8'))
def test_boundary_unresolved(): assert d()['comparisons']['R2200_PRINT_BOUNDARY']['exact_inclusive_side']=='UNRESOLVED'
def test_boundary_profile_split(): assert d()['comparisons']['R2200_PRINT_BOUNDARY']['state']=='PROFILE_SPLIT_BOUNDARY'
def test_a1237_correction(): assert d()['comparisons']['A1237']['corrected_reading_required'] is True
def test_vhv_official_not_machine(): assert d()['comparisons']['VHV2814_1918']['official_annual_print'] is True and d()['comparisons']['VHV2814_1918']['machine_table'] is False
