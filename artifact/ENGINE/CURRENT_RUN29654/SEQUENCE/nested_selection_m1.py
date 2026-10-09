def outer_splits(n,min_train=30,horizon=1,step=5,gap=0):
 if min_train<10 or horizon<1 or step<1 or gap<0: raise ValueError('invalid params')
 out=[];end=min_train
 while end+gap+horizon<=n:
  out.append((tuple(range(end)),tuple(range(end+gap,end+gap+horizon))))
  end+=step
 return out

def inner_splits(train_indices,min_inner=15,horizon=1,step=3):
 n=len(train_indices);out=[];end=min_inner
 while end+horizon<=n:
  tr=tuple(train_indices[:end]);te=tuple(train_indices[end:end+horizon]);out.append((tr,te));end+=step
 return out

def select_model(model_scores_by_fold):
 if not model_scores_by_fold:return {'state':'BLOCKED_NO_MODELS'}
 means={}
 for model,scores in model_scores_by_fold.items():
  if not scores: continue
  means[model]=sum(scores)/len(scores)
 if not means:return {'state':'BLOCKED_NO_SCORES'}
 best=max(sorted(means),key=lambda m:means[m])
 return {'state':'SELECTED','model':best,'mean_inner_score':means[best],'all_mean_scores':means}

def nested_protocol(n,models,min_train=30):
 outer=outer_splits(n,min_train=min_train)
 return {'state':'READY' if outer and models else 'INSUFFICIENT_DATA','outer_folds':outer,'models':tuple(models),'selection_scope':'INNER_ONLY','final_evaluation_scope':'OUTER_ONLY'}
