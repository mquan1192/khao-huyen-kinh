from pathlib import Path
import importlib.util,sys

def _load(name,path):
    s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);sys.modules[name]=m;s.loader.exec_module(m);return m
BASE=Path(__file__).parents[1]
BT=_load('khk_l1_bt',BASE/'FENGSHUI'/'bat_trach_transform_l1.py')
WT=_load('khk_l1_wt',BASE/'FENGSHUI'/'luantou_water_observation_l1.py')

def evaluate(house_trigram=None,zones=None,water_observation=None):
    if house_trigram is None:return {'state':'BLOCKED_MISSING_HOUSE_PROFILE'}
    out={'state':'BOUNDED_FENGSHUI_V2_L1','profile':'XIEJI_DA_YOU_NIAN_L1','zones':[],'traditional_only':True,'guaranteed_outcomes':False}
    for z in zones or []:
        if 'direction' not in z:return {'state':'BLOCKED_MISSING_ZONE_DIRECTION'}
        out['zones'].append({**z,'assessment':BT.relation(house_trigram,z['direction'])})
    if water_observation is not None:
        out['water']=WT.classify(**water_observation)
    return out
