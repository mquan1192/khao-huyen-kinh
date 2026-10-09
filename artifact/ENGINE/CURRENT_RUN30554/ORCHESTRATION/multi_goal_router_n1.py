LANES={'PERSONAL_DESTINY','QUESTION_DIVINATION','FENGSHUI','AUSPICIOUS_DATE','SEQUENCE_INTELLIGENCE','TIMING_STRATEGY'}
ALIASES={'DESTINY':'PERSONAL_DESTINY','NATAL':'PERSONAL_DESTINY','DIVINATION':'QUESTION_DIVINATION','QUESTION':'QUESTION_DIVINATION','DATE':'AUSPICIOUS_DATE','TRACH_NHAT':'AUSPICIOUS_DATE','SEQUENCE':'SEQUENCE_INTELLIGENCE','NUMBERS':'SEQUENCE_INTELLIGENCE','FENG_SHUI':'FENGSHUI','TIMING':'TIMING_STRATEGY'}
REQ={
 'PERSONAL_DESTINY':{'birth_datetime','timezone'},
 'QUESTION_DIVINATION':{'question'},
 'FENGSHUI':{'sitting_bearing','facing_bearing'},
 'AUSPICIOUS_DATE':{'action_type','date_start','date_end','timezone'},
 'SEQUENCE_INTELLIGENCE':{'dataset_type','rows','provenance'},
 'TIMING_STRATEGY':{'goal','date_start','date_end','timezone'},
}
DEPS={'AUSPICIOUS_DATE':set(),'FENGSHUI':set(),'PERSONAL_DESTINY':set(),'QUESTION_DIVINATION':set(),'SEQUENCE_INTELLIGENCE':set(),'TIMING_STRATEGY':set()}

def normalize(goals):
 out=[]
 for g in goals:
  x=ALIASES.get(str(g).upper().strip(),str(g).upper().strip())
  if x in LANES and x not in out:out.append(x)
 return out
def route(goals,payload):
 lanes=normalize(goals)
 if not lanes:return {'state':'INTENT_REQUIRED','lanes':[]}
 missing={lane:sorted(k for k in REQ[lane] if payload.get(k) in (None,'')) for lane in lanes}
 missing={k:v for k,v in missing.items() if v}
 return {'state':'READY' if not missing else 'MISSING_INPUT','lanes':lanes,'missing_by_lane':missing,'majority_vote':False}
def minimal_fields(goals):
 lanes=normalize(goals);fields=set()
 for lane in lanes:fields|=REQ[lane]
 return tuple(sorted(fields))
