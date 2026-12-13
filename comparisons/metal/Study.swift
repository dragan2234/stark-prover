import Foundation
import Metal

func now() -> UInt64 { DispatchTime.now().uptimeNanoseconds }
let start = now()
let device = MTLCreateSystemDefaultDevice()!
let queue = device.makeCommandQueue()!
let source = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8)
let lib = try device.makeLibrary(source: source, options: nil)
var kernels = [String: MTLComputePipelineState]()
for name in ["product","fold","permute","stage","leaves","parents"] {
    kernels[name] = try device.makeComputePipelineState(function: lib.makeFunction(name: name)!)
}
let setup = now()-start
let input = FileHandle.standardInput
func request(_ op: Int,_ n: Int,_ width: Int,_ block: Int) {
    precondition((0...3).contains(op) && (1...3).contains(width))
    precondition(n >= 2 && n <= 4194304 && n.nonzeroBitCount == 1)
    precondition(block.nonzeroBitCount == 1 && block <= n)
    let words = op == 3 ? n*width : (op == 2 ? 3*n : 2*n)
    let data = input.readData(ofLength: words*4)
    precondition(data.count == words*4)
    let t = now()
    let a = data.withUnsafeBytes { device.makeBuffer(bytes: $0.baseAddress!, length: data.count, options:.storageModeShared)! }
    let b = device.makeBuffer(length: op == 3 ? (2*n-1)*32 : n*4, options:.storageModeShared)!
    let allocated = now()
    let cmd = queue.makeCommandBuffer()!
    let enc = cmd.makeComputeCommandEncoder()!
    enc.setBuffer(a, offset:0,index:0)
    enc.setBuffer(b, offset:0,index:1)
    func run(_ name: String,_ size: Int,_ h: Int = 0,_ from: Int = 0,_ dest: Int = 0) {
        let pipeline = kernels[name]!
        enc.setComputePipelineState(pipeline)
        var args = SIMD4<UInt32>(UInt32(n),UInt32(h),UInt32(from),UInt32(dest))
        enc.setBytes(&args,length:16,index:2)
        enc.dispatchThreads(MTLSize(width:size,height:1,depth:1),threadsPerThreadgroup:MTLSize(width:min(256,pipeline.maxTotalThreadsPerThreadgroup),height:1,depth:1))
        enc.memoryBarrier(scope:.buffers)
    }
    var offset = 0
    if op == 3 {
        run("leaves",n,width)
        var count = n
        while count > 1 {
            run("parents",count/2,0,offset*8,(offset+count)*8)
            offset += count
            count /= 2
        }
        offset = 2*(n-n/block)*32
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
    out.write(Data(bytesNoCopy:b.contents().advanced(by:offset),count:b.length-offset,deallocator:.none))
    withExtendedLifetime(b) {}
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
