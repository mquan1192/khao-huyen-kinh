"""Run7054: provenance/status propagation over Ziwei construction dependencies."""
from dataclasses import dataclass
ORDER=('BIRTH_INPUT','CALENDAR_STATE','MING_SHEN','TWELVE_PALACES','WUXING_JU','ZIWEI_SEED','MAIN_STARS','AUXILIARIES','SIHUA','DYNAMIC')
DEPS={'CALENDAR_STATE':('BIRTH_INPUT',),'MING_SHEN':('CALENDAR_STATE',),'TWELVE_PALACES':('MING_SHEN',),'WUXING_JU':('TWELVE_PALACES',),'ZIWEI_SEED':('WUXING_JU',),'MAIN_STARS':('ZIWEI_SEED',),'AUXILIARIES':('CALENDAR_STATE',),'SIHUA':('CALENDAR_STATE',),'DYNAMIC':('CALENDAR_STATE',)}
RANK={'EXECUTABLE':0,'PROFILE_SPECIFIC':1,'PARTIAL':2,'BLOCKED':3,'UNRESOLVED':4}
def propagate(local:dict)->dict:
 out={}
 for n in ORDER:
  own=local.get(n,'UNRESOLVED'); upstream=[out[d] for d in DEPS.get(n,())]
  worst=max([own,*upstream],key=lambda x:RANK[x]) if upstream else own
  out[n]=worst
 return out
