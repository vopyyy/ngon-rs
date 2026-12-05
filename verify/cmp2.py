import sys
a=[l.split() for l in open(sys.argv[1]) if l[0].isdigit()]
b=[l.split() for l in open(sys.argv[2]) if l[0].isdigit()]
names=['f','px','py','vx','vy','gnd','crouch','yOff','hlcd']
bad=0
for ra,rb in zip(a,b):
    for k,(x,y) in enumerate(zip(ra,rb)):
        if float(x)!=float(y):
            print('first diff frame',ra[0],names[k],x,y); bad=1; break
    if bad: break
print('frames',min(len(a),len(b)),'MATCH' if not bad else 'MISMATCH')
