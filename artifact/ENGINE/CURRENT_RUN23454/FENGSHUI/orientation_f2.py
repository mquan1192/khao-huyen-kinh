def normalize(deg): return float(deg)%360
def opposite(deg): return (normalize(deg)+180)%360
def check_axis(sitting,facing,tolerance=12.0):
 s,f=normalize(sitting),normalize(facing);err=abs(((f-opposite(s)+180)%360)-180)
 return {'state':'AXIS_OK' if err<=tolerance else 'AXIS_INCONSISTENT','sitting':s,'facing':f,'axis_error_deg':err}
