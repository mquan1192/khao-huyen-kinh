import yaml,pathlib
D=yaml.safe_load((pathlib.Path(__file__).parents[1]/'REGISTRIES'/'C18_DEPENDENCY_GRAPH_V1.yaml').read_text(encoding='utf-8'))
def node_state(name): return D['nodes'][name]['state']
def downstream(name): return [e['to'] for e in D['edges'] if e['from']==name]
def independent_feature_representatives(features):
    # Collapse by connected components of declared dependency groups, not by exact group tuple.
    features=list(features); remaining=set(features); comps=[]
    groups=[set(v) for v in D['dependency_groups'].values()]
    while remaining:
        seed=next(x for x in features if x in remaining); comp={seed}; changed=True
        while changed:
            changed=False
            for grp in groups:
                if comp & grp:
                    add=(grp & remaining)-comp
                    if add: comp|=add; changed=True
        remaining-=comp; comps.append(comp)
    return [next(x for x in features if x in c) for c in comps]
def naive_additive_vote_allowed(): return False
