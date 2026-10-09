"""Run8754: semantic signatures and doc/runtime drift detection for Ziwei operators."""
BRANCHES=('子','丑','寅','卯','辰','巳','午','未','申','酉','戌','亥')
REQUIRED=('operator','input','start','direction','offset_basis')

def signature(profile):
    missing=tuple(k for k in REQUIRED if not profile.get(k))
    if missing: raise ValueError('missing:'+','.join(missing))
    return tuple(profile[k] for k in REQUIRED)

def same_semantics(a,b):
    return signature(a)==signature(b)

def drift(a,b):
    return a.get('project')==b.get('project') and a.get('operator')==b.get('operator') and not same_semantics(a,b)

def place(start,direction,hour_index):
    if start not in BRANCHES: raise ValueError('start')
    if direction not in ('FORWARD','REVERSE'): raise ValueError('direction')
    if not 0<=hour_index<12: raise ValueError('hour_index')
    i=BRANCHES.index(start); step=hour_index if direction=='FORWARD' else -hour_index
    return BRANCHES[(i+step)%12]

def differing_offsets(start='寅'):
    return tuple(i for i in range(12) if place(start,'FORWARD',i)!=place(start,'REVERSE',i))

def adjudicate(profiles):
    sigs={signature(p) for p in profiles if p.get('evidence_class') in ('PASSAGE_TRANSCRIPTION','FACSIMILE_PAGE')}
    if not sigs:return 'BLOCKED'
    return 'RESOLVED' if len(sigs)==1 else 'PROFILE_SPLIT'
