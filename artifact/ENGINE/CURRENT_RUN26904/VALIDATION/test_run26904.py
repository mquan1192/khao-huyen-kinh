import importlib.util,pathlib
P=pathlib.Path(__file__).parents[1]/'TRACH_NHAT'/'hour_table_j1.py';s=importlib.util.spec_from_file_location('m',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_ready_for_verified_day(): assert m.source_table_day('甲子')['state']=='SOURCE_TABLE_READY'
def test_renzi_blocked(): assert m.source_table_day('壬子')['state']=='BLOCKED_TRANSCRIPTION_GAP'
def test_jihai_review(): assert m.source_table_day('己亥')['state']=='REVIEW_REQUIRED_TRANSCRIPTION'
def test_no_fallback_by_default(): assert m.select_hours('丙寅')['selection_state']=='REVIEW_REQUIRED_TRANSCRIPTION'
def test_fallback_never_full_claim():
    x=m.select_hours('丙寅','寅',allow_bounded_fallback=True); assert x['selection_state']=='BOUNDED_RELATION_FALLBACK' and x['full_hour_table_claim'] is False and x['claim']=='FORMAL_BOUNDED_FALLBACK'
