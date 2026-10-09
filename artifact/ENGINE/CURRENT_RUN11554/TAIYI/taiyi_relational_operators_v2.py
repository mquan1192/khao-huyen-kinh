def yan(shiji_pos,taiyi_pos): return shiji_pos==taiyi_pos
def qiu(positions,taiyi_pos): return {k:(v==taiyi_pos) for k,v in positions.items()}
def guan(a,b): return a==b
def relation_diagnostic(kind,**kw):
 if kind=='掩':return {'status':'EXECUTABLE_SELECTED_RELATION','match':yan(kw['shiji_pos'],kw['taiyi_pos'])}
 if kind=='囚':return {'status':'EXECUTABLE_SELECTED_RELATION','matches':qiu(kw['positions'],kw['taiyi_pos'])}
 if kind=='關':return {'status':'EXECUTABLE_SELECTED_RELATION','match':guan(kw['a'],kw['b'])}
 return {'status':'BLOCKED_UNFORMALIZED_RELATION'}
def full_taiyi_engine_ready():return False
