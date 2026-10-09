from statistics import mean
def ar1_fit(xs):
 if len(xs)<3:return {'state':'INSUFFICIENT_DATA'}
 x,y=xs[:-1],xs[1:];mx,my=mean(x),mean(y);den=sum((a-mx)**2 for a in x)
 phi=0.0 if den==0 else sum((a-mx)*(b-my) for a,b in zip(x,y))/den
 intercept=my-phi*mx
 return {'state':'FIT','phi':phi,'intercept':intercept,'forecast':intercept+phi*xs[-1]}
def ses_forecast(xs,alpha=.3):
 if not xs:return {'state':'INSUFFICIENT_DATA'}
 if not 0<alpha<=1:raise ValueError('alpha')
 level=float(xs[0])
 for x in xs[1:]: level=alpha*x+(1-alpha)*level
 return {'state':'FIT','alpha':alpha,'forecast':level}
