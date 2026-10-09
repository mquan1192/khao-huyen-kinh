from __future__ import annotations
from pathlib import Path
import yaml, importlib.util
ROOT=Path(__file__).resolve().parents[2]
REG=ROOT/'CURRENT_RUN26854'/'REGISTRIES'/'J1_VERIFIED_HOUR_TABLE_SUBSET.yaml'
D=yaml.safe_load(REG.read_text(encoding='utf-8'))
BRANCHES=list('子丑寅卯辰巳午未申酉戌亥')
def _load_d3():
    p=ROOT/'CURRENT_RUN22054'/'TRACH_NHAT'/'hour_selector_d3.py'
    s=importlib.util.spec_from_file_location('hour_d3',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m

def source_table_day(day_ganzhi):
    if day_ganzhi=='壬子':
        return {'state':'BLOCKED_TRANSCRIPTION_GAP','day_ganzhi':day_ganzhi,'profile':D['profile'],'full_hour_table_claim':False,'source':D['source'],'reason':'Current web transcription has no 壬子日十二時 heading; page-image verification required.'}
    if day_ganzhi=='己亥':
        return {'state':'REVIEW_REQUIRED_TRANSCRIPTION','day_ganzhi':day_ganzhi,'profile':D['profile'],'full_hour_table_claim':False,'source':D['source'],'reason':'Current transcription heading reads 巳亥日十二時; do not normalize silently.'}
    row=D['days'].get(day_ganzhi)
    if not row:
        return {'state':'REVIEW_REQUIRED_TRANSCRIPTION','day_ganzhi':day_ganzhi,'profile':D['profile'],'full_hour_table_claim':False,'source':D['source'],'reason':'Day not in verified complete-day subset.'}
    return {'state':'SOURCE_TABLE_READY','day_ganzhi':day_ganzhi,'profile':D['profile'],'full_hour_table_claim':False,'confidence':row['confidence'],'source_lines':row['source_lines'],'source':D['source'],'cells':row['cells']}

def select_hours(day_ganzhi,day_branch=None,top_n=4,allow_bounded_fallback=False):
    src=source_table_day(day_ganzhi)
    if src['state']=='SOURCE_TABLE_READY':
        return {'selection_state':'SOURCE_TABLE_READY','table':src,'fallback_used':False,'claim':'TRADITIONAL_SOURCE_TABLE_SUBSET'}
    if allow_bounded_fallback and day_branch:
        d3=_load_d3().suggest_hours(day_branch,top_n=top_n)
        return {'selection_state':'BOUNDED_RELATION_FALLBACK','table':src,'fallback':d3,'fallback_used':True,'claim':'FORMAL_BOUNDED_FALLBACK','full_hour_table_claim':False,'warning':'Fallback does not fill or verify 卷32 table cells.'}
    return {'selection_state':src['state'],'table':src,'fallback_used':False,'claim':'NO_AUTO_SELECTION'}
