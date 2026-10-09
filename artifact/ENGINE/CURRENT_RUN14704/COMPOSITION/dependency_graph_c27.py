def dependency_tokens(node):
    keys=('work','witness','profile','dataset','derived_from')
    return {f'{k}:{v}' for k in keys for v in ([node.get(k)] if not isinstance(node.get(k),list) else node.get(k)) if v}

def connected_components(nodes):
    ids=[n['id'] for n in nodes]; tok={n['id']:dependency_tokens(n) for n in nodes}; adj={i:set() for i in ids}
    for a in ids:
        for b in ids:
            if a<b and tok[a]&tok[b]: adj[a].add(b);adj[b].add(a)
    seen=set(); comps=[]
    for i in ids:
        if i in seen: continue
        stack=[i];c=[];seen.add(i)
        while stack:
            x=stack.pop();c.append(x)
            for y in adj[x]:
                if y not in seen: seen.add(y);stack.append(y)
        comps.append(tuple(sorted(c)))
    return sorted(comps)

def independent_unit_count(nodes): return len(connected_components(nodes))
