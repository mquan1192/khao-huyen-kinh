# Source profile: 入地眼全書水法卷六. Observation envelope only.
CONVERGENCE={'SMALL':'小分合','SECONDARY':'次分合','GREAT':'大分合'}
MEETING={'FRONT':'前合','SIDE':'旁合','BACK':'後合'}

def classify(convergence=None,meeting=None,has_divide=None,has_join=None):
    if has_divide is False or has_join is False:
        return {'state':'OBSERVATION_INCOMPLETE_FORM','profile':'RUDIYAN_WATER_L1','traditional_assessment':'不成分合'}
    if convergence not in CONVERGENCE:
        return {'state':'REVIEW_REQUIRED','reason':'UNKNOWN_CONVERGENCE','profile':'RUDIYAN_WATER_L1'}
    if meeting not in MEETING:
        return {'state':'REVIEW_REQUIRED','reason':'UNKNOWN_MEETING','profile':'RUDIYAN_WATER_L1'}
    rank={'FRONT':1,'SIDE':2,'BACK':3}[meeting]
    return {'state':'SOURCE_BACKED_OBSERVATION','profile':'RUDIYAN_WATER_L1','convergence':CONVERGENCE[convergence],'meeting':MEETING[meeting],'meeting_rank_in_witness':rank,'guaranteed_outcome':False}
