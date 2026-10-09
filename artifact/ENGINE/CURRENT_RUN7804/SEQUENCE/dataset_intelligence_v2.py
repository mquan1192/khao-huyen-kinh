"""Run7804: dataset/process intelligence before forecasting."""
from collections import Counter
CLASSES=('DETERMINISTIC','STOCHASTIC','CYCLIC','EVENT_DRIVEN','SYMBOLIC_TRADITIONAL','MIXED','UNKNOWN')
def inspect(rows,declared_process=None):
 if not rows:return {'status':'EMPTY','process_class':'UNKNOWN','n':0}
 timestamps=[r.get('timestamp') for r in rows]; seqs=[tuple(r.get('sequence',())) for r in rows]
 missing_ts=sum(t is None for t in timestamps); duplicates=len(seqs)-len(set(seqs))
 lengths=Counter(map(len,seqs)); irregular_lengths=len(lengths)>1
 p=declared_process if declared_process in CLASSES else 'UNKNOWN'
 return {'status':'READY','process_class':p,'n':len(rows),'missing_timestamp':missing_ts,'duplicate_sequences':duplicates,'irregular_lengths':irregular_lengths,'length_distribution':dict(lengths),'classification_inferred':False}
