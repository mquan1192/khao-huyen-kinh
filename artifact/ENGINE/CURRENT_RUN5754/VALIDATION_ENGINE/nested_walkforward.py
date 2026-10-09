from dataclasses import dataclass
@dataclass(frozen=True)
class OuterFold:
 train_indices:tuple; test_indices:tuple

def outer_splits(n,min_train,horizon=1,step=1):
    if min_train<2 or horizon<1 or step<1: raise ValueError('invalid')
    out=[]; end=min_train
    while end+horizon<=n:
        out.append(OuterFold(tuple(range(end)),tuple(range(end,end+horizon))))
        end+=step
    return tuple(out)

def nested_select(values, *, min_train, candidates, selector, evaluator):
    out=[]
    for fold in outer_splits(len(values),min_train):
        train=[values[i] for i in fold.train_indices]
        model=selector(tuple(train),tuple(candidates))
        score=evaluator(model,tuple(train),tuple(values[i] for i in fold.test_indices))
        out.append({'train_indices':fold.train_indices,'test_indices':fold.test_indices,'selected_model':model,'score':score,'status':'OUTER_TEST_ONLY'})
    return tuple(out)

def assert_no_outer_test_in_train(rows):
    return all(max(r['train_indices']) < min(r['test_indices']) for r in rows if r['train_indices'] and r['test_indices'])
