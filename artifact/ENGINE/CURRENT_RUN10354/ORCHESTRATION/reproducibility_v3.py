import json,hashlib
def canonical_hash(x): return hashlib.sha256(json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()).hexdigest()
def reproducible_rule_is_empirical_forecast(): return False
def stable(a,b): return canonical_hash(a)==canonical_hash(b)
