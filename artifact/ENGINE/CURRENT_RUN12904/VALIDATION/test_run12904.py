from pathlib import Path
import importlib.util,yaml
ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('m',ROOT/'CURRENT_RUN12904/DLR/ke64_c21.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def reg(): return yaml.safe_load((ROOT/'CURRENT_RUN12904/REGISTRIES/DLR_64KE_C21_INVENTORY_V3.yaml').read_text(encoding='utf-8'))
def test_four_volume_router(): assert [m.source_record(x)['volume'] for x in ['元首課','官爵課','遊子課','殃咎課']]==[7,8,9,10]
def test_slots_64(): assert len(m.slot_inventory())==64
def test_no_false_full(): assert m.full_64_operator_ready() is False and reg()['full_64_operator_ready'] is False
def test_guard(): assert reg()['guard']=='SOURCE_INDEXED_NE_OPERATOR_EXECUTABLE'
