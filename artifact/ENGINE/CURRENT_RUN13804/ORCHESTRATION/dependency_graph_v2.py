import yaml
from pathlib import Path
D=yaml.safe_load((Path(__file__).parents[1]/'REGISTRIES'/'C24_DEPENDENCY_GRAPH_V2.yaml').read_text(encoding='utf-8'))
def direct(name): return [e['to'] for e in D['edges'] if e['from']==name]
def transitive(name):
    seen=set(); stack=list(direct(name))
    while stack:
        x=stack.pop()
        if x in seen: continue
        seen.add(x); stack.extend(direct(x))
    return sorted(seen)
def components(features):
    features=list(dict.fromkeys(features)); remaining=set(features); groups=[set(v)&remaining for v in D['dependency_groups'].values()]
    # dependency edges also connect selected features for de-duplication
    und=[{e['from'],e['to']} & remaining for e in D['edges']]
    groups += [g for g in und if len(g)>1]
    out=[]
    while remaining:
        seed=next(x for x in features if x in remaining); comp={seed}; changed=True
        while changed:
            changed=False
            for g in groups:
                if comp & g:
                    add=(g & remaining)-comp
                    if add: comp|=add; changed=True
        remaining-=comp; out.append(sorted(comp))
    return out
def independent_representatives(features): return [c[0] for c in components(features)]
def naive_additive_vote_allowed(): return False
