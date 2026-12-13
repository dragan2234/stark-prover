import Foundation
import Metal

func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds }
let start = now()
let env=ProcessInfo.processInfo.environment
let fusion=Int(env["P2_FUSE"] ?? "1")!
precondition(fusion.nonzeroBitCount==1 && fusion <= 128)
let device = MTLCreateSystemDefaultDevice()!
let queue = device.makeCommandQueue()!
let source = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8)
let lib = try device.makeLibrary(source: source, options: nil)
var kernels = [String: MTLComputePipelineState]()
for name in ["product","fold","permute","stage","leaves","parents","checkpoints"] {
    kernels[name] = try device.makeComputePipelineState(function: lib.makeFunction(name: name)!)
}
let setup = now()-start
let input = FileHandle.standardInput
let direct = env["P2_DIRECT"] == "1"
let reuse = env["P2_REUSE"] == "1"
var sourcePool: MTLBuffer?
var resultPool: MTLBuffer?
func buffer(_ pool: inout MTLBuffer?, _ size: Int) -> MTLBuffer {
    if let old = pool, old.length >= size { return old }
    let new = device.makeBuffer(length:size, options:.storageModeShared)!
    if reuse { pool = new }
    return new
}
func request(_ op: Int,_ n: Int,_ width: Int,_ block: Int) {
    precondition((0...3).contains(op) && (1...3).contains(width))
    precondition(n >= 2 && n <= 4194304 && n.nonzeroBitCount == 1)
    precondition(block.nonzeroBitCount == 1 && block <= n)
    let factor = op == 3 ? min(block,fusion) : 1
    let words = op == 3 ? n*width : (op == 2 ? 3*n : 2*n)
    let beforeRead=now()
    let a: MTLBuffer
    let t: UInt64
    if direct {
        a = buffer(&sourcePool, words*4)
        var done = 0
        while done < words*4 {
            let count = Darwin.read(STDIN_FILENO,a.contents().advanced(by:done),words*4-done)
            if count < 0 && errno == EINTR { continue }
            precondition(count > 0)
            done += count
        }
        t = now()
    } else {
        let data = input.readData(ofLength: words*4)
        precondition(data.count == words*4)
        t = now()
        if reuse {
            a = buffer(&sourcePool, words*4)
            data.copyBytes(to:a.contents().assumingMemoryBound(to:UInt8.self),count:words*4)
        } else {
            a = data.withUnsafeBytes { device.makeBuffer(bytes: $0.baseAddress!, length: data.count, options:.storageModeShared)! }
        }
    }
    let logical = op == 3 ? (2*(n/factor)-1)*32 : n*4
    let b = buffer(&resultPool, logical)
    let allocated = now()
    let cmd = queue.makeCommandBuffer()!
    let enc = cmd.makeComputeCommandEncoder()!
    enc.setBuffer(a, offset:0,index:0)
    enc.setBuffer(b, offset:0,index:1)
    var dispatches=0
    func run(_ name: String,_ size: Int,_ h: Int = 0,_ from: Int = 0,_ dest: Int = 0) {
        dispatches+=1
        let pipeline = kernels[name]!
        enc.setComputePipelineState(pipeline)
        var args = SIMD4<UInt32>(UInt32(n),UInt32(h),UInt32(from),UInt32(dest))
        enc.setBytes(&args,length:16,index:2)
        enc.dispatchThreads(MTLSize(width:size,height:1,depth:1),threadsPerThreadgroup:MTLSize(width:name=="checkpoints" ? 128 : min(256,pipeline.maxTotalThreadsPerThreadgroup),height:1,depth:1))
        enc.memoryBarrier(scope:.buffers)
    }
    var offset = 0
    if op == 3 {
        run(factor==1 ? "leaves" : "checkpoints",n,width,factor)
        var count = n/factor
        while count > 1 {
            run("parents",count/2,0,offset*8,(offset+count)*8)
            offset += count
            count /= 2
        }
        offset = 2*(n/factor-n/block)*32
    } else if op == 1 {
        run("permute",n,n.trailingZeroBitCount)
        var h = 1
        while h<n {run("stage",n/2,h);h *= 2}
    } else { run(op == 2 ? "fold" : "product",n) }
    enc.endEncoding()
    let encoded = now()
    cmd.commit()
    cmd.waitUntilCompleted()
    precondition(cmd.status == .completed)
    let end = now()
    let stats = [setup,allocated-t,encoded-allocated,end-encoded,UInt64(max(0,cmd.gpuEndTime-cmd.gpuStartTime)*1e9),UInt64(a.length+b.length)]
    let out = FileHandle.standardOutput
    out.write(stats.withUnsafeBytes { Data($0) })
    out.write(Data(bytesNoCopy:b.contents().advanced(by:offset),count:logical-offset,deallocator:.none))
    withExtendedLifetime(b) {}
    if env["P2_METRICS"] != nil {
        let written=now()
        var usage=rusage()
        getrusage(RUSAGE_SELF,&usage)
        let stat=[n,width,block,factor,dispatches,factor==1 ? 0 : kernels["checkpoints"]!.staticThreadgroupMemoryLength,words*4,logical,logical-offset,usage.ru_maxrss]
        let counters=stat.map(String.init)+stats.map(String.init)+[String(t-beforeRead),String(written-end)]
        FileHandle.standardError.write(Data(("TREE,"+counters.joined(separator:",")+"\n").utf8))
    }
    if let tag=ProcessInfo.processInfo.environment["METAL_RUN"] {
        var usage=rusage()
        getrusage(RUSAGE_SELF,&usage)
        FileHandle.standardError.write(Data("PROFILE,\(tag),\(op),\(n),\(usage.ru_maxrss),\(stats.last!)\n".utf8))
    }
}
while true {
    let header = input.readData(ofLength:16)
    if header.isEmpty {break}
    precondition(header.count == 16)
    let v = header.withUnsafeBytes { bytes in
        (0..<4).map { i in Int(bytes.loadUnaligned(fromByteOffset:4*i, as:UInt32.self)) }
    }
    autoreleasepool { request(v[0],v[1],v[2],v[3]) }
}
