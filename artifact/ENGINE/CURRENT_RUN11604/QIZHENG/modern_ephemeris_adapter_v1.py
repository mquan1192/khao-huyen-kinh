try:
 import swisseph as swe
except Exception:
 swe=None
BODIES=('SUN','MOON','MERCURY','VENUS','MARS','JUPITER','SATURN')
def runtime_info():
 return {'available':swe is not None,'library':'pyswisseph','version':getattr(swe,'__version__',None) if swe else None,'historical_qizheng_identity':False}
def julian_day_ut(year,month,day,hour=0.0):
 if swe is None: raise RuntimeError('pyswisseph unavailable')
 return swe.julday(year,month,day,hour,swe.GREG_CAL)
def seven_luminary_longitudes_ut(jd_ut):
 if swe is None:return {'status':'BLOCKED_RUNTIME_DEPENDENCY'}
 flags=swe.FLG_MOSEPH|swe.FLG_SPEED
 ids={'SUN':swe.SUN,'MOON':swe.MOON,'MERCURY':swe.MERCURY,'VENUS':swe.VENUS,'MARS':swe.MARS,'JUPITER':swe.JUPITER,'SATURN':swe.SATURN}
 out={};ret={}
 for name,pid in ids.items():
  xx,rf=swe.calc_ut(jd_ut,pid,flags);out[name]=xx[0]%360;ret[name]=rf
 return {'status':'MODERN_COMPUTATIONAL_EPHEMERIS','profile':'SWISSEPH_MOSEPH_TROPICAL_GEOCENTRIC_UT_V1','longitudes':out,'retflags':ret,'historical_qizheng_identity':False}
def traditional_mapping_gate(profile):
 required={'zodiac_frame','mansion_frame','lunar_node_profile','lunar_apogee_profile','ziqi_profile','house_profile'}
 missing=sorted(k for k in required if not profile.get(k))
 return {'status':'TRADITIONAL_MAPPING_READY' if not missing else 'BLOCKED_TRADITIONAL_FRAME_PROFILE','missing':missing}
