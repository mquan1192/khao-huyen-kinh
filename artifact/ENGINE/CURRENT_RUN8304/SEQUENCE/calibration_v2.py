"""Run8304: probability claims require calibrated probability outputs and proper scoring."""
import math
def brier(probs,ys):
 if len(probs)!=len(ys) or not probs:raise ValueError('aligned nonempty')
 return sum((p-y)**2 for p,y in zip(probs,ys))/len(probs)
def logloss(probs,ys,eps=1e-12):
 if len(probs)!=len(ys) or not probs:raise ValueError('aligned nonempty')
 return -sum(y*math.log(min(max(p,eps),1-eps))+(1-y)*math.log(min(max(1-p,eps),1-eps)) for p,y in zip(probs,ys))/len(probs)
def probability_gate(meta):return bool(meta.get('calibrated') and meta.get('proper_score_beats_baseline') and meta.get('prospective_or_holdout'))
