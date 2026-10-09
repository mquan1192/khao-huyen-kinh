import json,hashlib
GENESIS='0'*64
def event_hash(event):
 x={k:event[k] for k in sorted(event) if k!='hash'}
 return hashlib.sha256(json.dumps(x,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
def append_event(chain,kind,payload,*,at,actor='SYSTEM'):
 if not kind or not at:raise ValueError('kind/at required')
 prev=chain[-1]['hash'] if chain else GENESIS
 e={'seq':len(chain)+1,'kind':kind,'payload':payload,'at':at,'actor':actor,'prev_hash':prev}
 e['hash']=event_hash(e);return tuple(chain)+(e,)
def validate_chain(chain):
 prev=GENESIS
 for i,e in enumerate(chain,1):
  if e.get('seq')!=i or e.get('prev_hash')!=prev or e.get('hash')!=event_hash(e):return False
  prev=e['hash']
 return True
def lineage_root(chain):return chain[-1]['hash'] if chain else GENESIS
def audit_projection(chain):return tuple({'seq':e['seq'],'kind':e['kind'],'at':e['at'],'hash':e['hash']} for e in chain)
