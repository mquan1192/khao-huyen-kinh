def calibration_eligible(prediction): return prediction.get('type')=='PROBABILITY' and 0<=prediction.get('value',-1)<=1 and bool(prediction.get('event_definition'))
def brier(prob,outcome):
 if not 0<=prob<=1 or outcome not in (0,1):raise ValueError('invalid brier input')
 return (prob-outcome)**2
def error_record(*,prediction_id,error,profile,regime,missingness): return {'prediction_id':prediction_id,'error':error,'profile':profile,'regime':regime,'missingness':missingness}
def ranking_calibration(score): raise ValueError('ranking score not calibration-eligible')
