import sys
a=open(sys.argv[1]).read().strip().split('\n'); b=open(sys.argv[2]).read().strip().split('\n')
bad=0; maxrel=0
for i,(x,y) in enumerate(zip(a,b)):
    if x==y: continue
    xs=x.split(); ys=y.split()
    if xs[0] in ('pairs','ev'):
        print('DIFF',x,y); bad+=1; continue
    same=True
    for j,(p,q) in enumerate(zip(xs,ys)):
        if float(p)!=float(q):
            same=False
            d=abs(float(p)-float(q)); 
            if bad<8: print(f'line {i} frame {xs[0]} body {xs[1]} col {j}: js={p} rs={q} diff={d:.3g}')
    if not same: bad+=1
print('lines',len(a),len(b),'mismatching lines',bad)
