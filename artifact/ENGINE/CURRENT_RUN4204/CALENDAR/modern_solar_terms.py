from __future__ import annotations
from datetime import datetime, timezone, timedelta
import swisseph as swe

MONTH_JIE={1:('立春',315.0),2:('驚蟄',345.0),3:('清明',15.0),4:('立夏',45.0),5:('芒種',75.0),6:('小暑',105.0),7:('立秋',135.0),8:('白露',165.0),9:('寒露',195.0),10:('立冬',225.0),11:('大雪',255.0),12:('小寒',285.0)}

def _jd_utc(dt:datetime)->float:
    if dt.tzinfo is None: raise ValueError('datetime must be timezone-aware')
    u=dt.astimezone(timezone.utc)
    h=u.hour+u.minute/60+u.second/3600+u.microsecond/3_600_000_000
    return swe.julday(u.year,u.month,u.day,h,swe.GREG_CAL)

def sun_longitude_deg(dt:datetime)->float:
    xx,_=swe.calc_ut(_jd_utc(dt),swe.SUN)
    return float(xx[0])%360.0

def xjbf_month_from_longitude(lon:float)->int:
    return int(((lon-315.0)%360.0)//30.0)+1

def resolve_xjbf_solar_month(dt:datetime)->dict:
    lon=sun_longitude_deg(dt)
    idx=xjbf_month_from_longitude(lon)
    jie,target=MONTH_JIE[idx]
    return {'profile':'MODERN_FIXED_QI_SWISSEPH_V1','month_index':idx,'jie':jie,'sun_longitude_deg':lon,
            'epistemic':'ASTRONOMICAL_COMPUTATION + TRADITIONAL_MONTH_MAPPING','historical_jurisdiction_asserted':False}

def _angle_error(lon:float,target:float)->float:
    return ((lon-target+180.0)%360.0)-180.0

def find_longitude_crossing(start:datetime,end:datetime,target_deg:float,iterations:int=60)->datetime:
    if start.tzinfo is None or end.tzinfo is None: raise ValueError('timezone-aware datetimes required')
    a=start.astimezone(timezone.utc); b=end.astimezone(timezone.utc)
    fa=_angle_error(sun_longitude_deg(a),target_deg); fb=_angle_error(sun_longitude_deg(b),target_deg)
    if fa==0: return a
    if fb==0: return b
    if fa*fb>0: raise ValueError('interval does not bracket target longitude crossing')
    for _ in range(iterations):
        m=a+(b-a)/2
        fm=_angle_error(sun_longitude_deg(m),target_deg)
        if fa*fm<=0: b=m; fb=fm
        else: a=m; fa=fm
    return a+(b-a)/2
