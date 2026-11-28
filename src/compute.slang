struct Scene {
    ConstantBuffer<Uniforms> uniforms;
}

struct Uniforms {
    uint frame_count;
}

ParameterBlock<Scene> scene;

[shader("compute")]
[numthreads(1)]
void main(uint3 threadId: SV_DispatchThreadID) {

}