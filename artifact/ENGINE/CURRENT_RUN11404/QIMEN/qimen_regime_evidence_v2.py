from datetime import datetime
PROFILES={'CHAOJIE_ZHIRUN':'超接置閏','CHAIBU':'拆局補局','FIXED_5DAY':'fixed-five-day'}
def temporal_relation(futou_time,solar_term_time):
 if not isinstance(futou_time,datetime) or not isinstance(solar_term_time,datetime):return {'status':'BLOCKED_NEEDS_DATETIME'}
 if futou_time<solar_term_time:return {'status':'RELATION_RESOLVED','relation':'FUTOU_BEFORE_TERM','traditional_label':'超'}
 if futou_time>solar_term_time:return {'status':'RELATION_RESOLVED','relation':'TERM_BEFORE_FUTOU','traditional_label':'接'}
 return {'status':'RELATION_RESOLVED','relation':'COINCIDENT','traditional_label':'正授候選'}
def route(profile,*,futou_time=None,solar_term_time=None):
 if profile not in PROFILES:return {'status':'BLOCKED_UNKNOWN_PROFILE'}
 if profile=='FIXED_5DAY':return {'status':'COMPUTATIONAL_BASELINE_SELECTED','historical_identity':False}
 rel=temporal_relation(futou_time,solar_term_time)
 if rel['status'].startswith('BLOCKED'):return rel
 return {'status':'TRADITIONAL_TIMING_RELATION_RESOLVED','profile':profile,**rel,'full_ju_ready':False}
