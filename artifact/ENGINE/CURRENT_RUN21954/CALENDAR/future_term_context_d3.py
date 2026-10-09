from __future__ import annotations
from datetime import datetime,timedelta
from zoneinfo import ZoneInfo
from pathlib import Path
import importlib.util, sys
ROOT=Path(__file__).resolve().parents[2]
def _load(path,name):
 s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
MS=_load(ROOT/'CURRENT_RUN4204/CALENDAR/modern_solar_terms.py','modern_solar_terms')
sys.modules['modern_solar_terms']=MS
MC=_load(ROOT/'CURRENT_RUN4204/CALENDAR/modern_calendar_state.py','modern_calendar_state_d3')
TERM_SPECS={'立春':(2,4,315.0),'春分':(3,20,0.0),'立夏':(5,5,45.0),'夏至':(6,21,90.0),'立秋':(8,7,135.0),'秋分':(9,23,180.0),'立冬':(11,7,225.0)}
CYCLE=[MC.STEMS[i%10]+MC.BRANCHES[i%12] for i in range(60)]
def ganzhi_index(gz):return CYCLE.index(gz)
def term_anchors(year:int,timezone_name:str='Asia/Ho_Chi_Minh'):
 tz=ZoneInfo(timezone_name); out={}
 for name,(month,day,target) in TERM_SPECS.items():
  center=datetime(year,month,day,12,tzinfo=tz); cross=MS.find_longitude_crossing(center-timedelta(days=5),center+timedelta(days=5),target)
  local=cross.astimezone(tz); date=local.date();gz=MC.day_ganzhi_for_local_civil_date(date.year,date.month,date.day)
  out[name]={'datetime':local.isoformat(),'date':date.isoformat(),'ordinal':date.toordinal(),'day_ganzhi':gz,'sexagenary_index':ganzhi_index(gz),'target_longitude':target}
 return {'profile':'MODERN_FIXED_QI_SWISSEPH_TERM_ANCHORS_D3','timezone':timezone_name,'year':year,'terms':out,'historical_jurisdiction_asserted':False}
