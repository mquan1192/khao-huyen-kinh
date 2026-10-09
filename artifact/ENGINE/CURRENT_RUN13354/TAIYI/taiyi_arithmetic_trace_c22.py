def residues(accumulated):
    if not isinstance(accumulated,int) or accumulated<0: raise ValueError('nonnegative integer accumulated count required')
    r360=accumulated%360; r72=r360%72; r24=r72%24
    return {'r360':r360,'r72':r72,'r24':r24,'three_quotient':r24//3,'three_remainder':r24%3}
def ji_trace(accumulated):
    r360=accumulated%360; return {'cycle_360':accumulated//360,'within_360':r360,'ji_60':r360//60,'within_60':r360%60}
def taiyi_trace(accumulated):
    return {'status':'EXECUTABLE_ARITHMETIC_TRACE_PROFILE_SPECIFIC','profile':'TAIYI_JINJING_SIKU_V1',**residues(accumulated),'final_named_palace_status':'PROFILE_COUNTING_LAYER_REQUIRED'}
