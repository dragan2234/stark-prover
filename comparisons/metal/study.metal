#include <metal_stdlib>
using namespace metal;
constant uint p=2013265921;
uint addf(uint a,uint b){return min(a+b,a+b-p);}
uint subf(uint a,uint b){return addf(a,p-b);}
uint reduce(uint x,uint y){
    uint q=(x*y)*2281701377u;
    return subf(mulhi(x,y),mulhi(q,p));
}
uint mulf(uint a,uint b){return reduce(reduce(a,b),1172168163u);}
kernel void product(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    y[i]=mulf(x[i],x[i+args.x]);
}
kernel void fold(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    uint a=x[i],b=x[i+args.x];
    uint v=addf(addf(a,b),mulf(x[i+2*args.x],subf(a,b)));
    y[i]=(v+(v&1)*p)>>1;
}
kernel void permute(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    y[reverse_bits(i)>>(32-args.y)]=x[i];
}
kernel void stage(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    uint h=args.y,j=i%h,k=2*i-j;
    uint a=y[k],b=mulf(y[k+h],x[args.x+j*(args.x/(2*h))]);
    y[k]=addf(a,b);y[k+h]=subf(a,b);
}
constant uint iv[8]={0x6A09E667,0xBB67AE85,0x3C6EF372,0xA54FF53A,0x510E527F,0x9B05688C,0x1F83D9AB,0x5BE0CD19};
void g(thread uint &a,thread uint &b,thread uint &c,thread uint &d,uint x,uint y){
    a+=b+x; d=rotate(d^a,16u); c+=d; b=rotate(b^c,20u);
    a+=b+y; d=rotate(d^a,24u); c+=d; b=rotate(b^c,25u);
}
void compress(thread uint *cv,thread uint *m,uint len,uint flags){
    uint v[16];
    for(int i=0;i<8;i++)v[i]=cv[i];
    for(int i=0;i<4;i++)v[8+i]=iv[i];
    v[12]=0;v[13]=0;v[14]=len;v[15]=flags;
    constexpr int perm[16]={2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8};
    #pragma unroll
    for(int r=0;r<7;r++){
        #pragma unroll
        for(int j=0;j<4;j++)g(v[j],v[j+4],v[j+8],v[j+12],m[2*j],m[2*j+1]);
        #pragma unroll
        for(int j=0;j<4;j++)g(v[j],v[4+(j+1)%4],v[8+(j+2)%4],v[12+(j+3)%4],m[8+2*j],m[9+2*j]);
        uint tmp[16];
        #pragma unroll
        for(int j=0;j<16;j++)tmp[j]=m[perm[j]];
        #pragma unroll
        for(int j=0;j<16;j++)m[j]=tmp[j];
    }
    for(int j=0;j<8;j++)cv[j]=v[j]^v[j+8];
}
kernel void leaves(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    uint cv[8],m[16]={};
    for(int j=0;j<8;j++)cv[j]=iv[j];
    uint carry=i;
    m[0]=i<<8;
    for(uint j=0;j<args.y;j++){
        uint a=x[i*args.y+j];
        m[j+1]=(a<<8)|(carry>>24);
        carry=a;
    }
    m[args.y+1]=carry>>24;
    compress(cv,m,5+4*args.y,11);
    for(int j=0;j<8;j++)y[8*i+j]=cv[j];
}
kernel void parents(device uint *x [[buffer(0)]],device uint *y [[buffer(1)]],constant uint4& args [[buffer(2)]],uint i [[thread_position_in_grid]]){
    uint cv[8],m[16],carry=1;
    for(int j=0;j<8;j++)cv[j]=iv[j];
    for(int j=0;j<16;j++){
        uint a=y[args.z+16*i+j];
        m[j]=(a<<8)|carry;carry=a>>24;
    }
    compress(cv,m,64,1);
    m[0]=carry;
    for(int j=1;j<16;j++)m[j]=0;
    compress(cv,m,1,10);
    for(int j=0;j<8;j++)y[args.w+8*i+j]=cv[j];
}

// Each 128-lane tile contains one or more aligned subtrees. A child
// remains in its original slot until its parent replaces the left child.
kernel void checkpoints(device uint *x [[buffer(0)]], device uint *y [[buffer(1)]],
        constant uint4 &args [[buffer(2)]], uint i [[thread_position_in_grid]],
        uint lane [[thread_index_in_threadgroup]]) {
    threadgroup uint tile[128*8];
    uint cv[8], m[16]={};
    for(uint j=0;j<8;j++) cv[j]=iv[j];
    uint carry=i;
    m[0]=i<<8;
    for(uint j=0;j<args.y;j++){
        uint a=x[i*args.y+j];
        m[j+1]=(a<<8)|(carry>>24);
        carry=a;
    }
    m[args.y+1]=carry>>24;
    compress(cv,m,5+4*args.y,11);
    for(uint j=0;j<8;j++) tile[8*lane+j]=cv[j];
    for(uint stride=1;stride<args.z;stride*=2){
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if((lane & (2*stride-1))==0){
            for(uint j=0;j<8;j++) cv[j]=iv[j];
            carry=1;
            for(uint j=0;j<16;j++){
                uint a=tile[8*(lane+(j>=8?stride:0))+(j%8)];
                m[j]=(a<<8)|carry;
                carry=a>>24;
            }
            compress(cv,m,64,1);
            m[0]=carry;
            for(uint j=1;j<16;j++) m[j]=0;
            compress(cv,m,1,10);
            for(uint j=0;j<8;j++) tile[8*lane+j]=cv[j];
        }
    }
    if(i%args.z==0) for(uint j=0;j<8;j++) y[8*(i/args.z)+j]=cv[j];
}
