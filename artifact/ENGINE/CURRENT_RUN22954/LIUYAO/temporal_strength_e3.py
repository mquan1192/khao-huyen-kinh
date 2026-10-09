OPP={'子':'午','午':'子','丑':'未','未':'丑','寅':'申','申':'寅','卯':'酉','酉':'卯','辰':'戌','戌':'辰','巳':'亥','亥':'巳'}
def evaluate(line_branch,month_branch,day_branch):
 out=[]
 if line_branch==month_branch: out.append('臨月建')
 if OPP.get(month_branch)==line_branch: out.append('月破')
 if line_branch==day_branch: out.append('臨日辰')
 if OPP.get(day_branch)==line_branch: out.append('日沖')
 return {'profile':'ZENSHAN_BUYI_MONTH_DAY_V1','signals':out,'auto_verdict':False}
