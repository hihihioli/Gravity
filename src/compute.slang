struct Scene {
    ConstantBuffer<Uniforms> uniforms;
}

struct Bodies {
    RWStructuredBuffer<float> masses;
    RWStructuredBuffer<float2> positions;
    RWStructuredBuffer<float2> velocities;
    RWStructuredBuffer<float2> accelerations;
    RWStructuredBuffer<float4> colors;
    RWStructuredBuffer<float> radii;
    RWStructuredBuffer<Circle> circles;
}

struct Uniforms {
    uint frame_count;
}

ParameterBlock<Scene> scene;
ParameterBlock<Bodies> bodies;

[shader("compute")]
[numthreads(1)]
void main(uint3 threadId: SV_DispatchThreadID) {
    Circle circle = bodies.circles[threadId.x];
    circle.color = packUnorm4x8(bodies.colors[threadId.x]);
    circle.radius = bodies.radii[threadId.x];
    circle.position = bodies.positions[threadId.x];

    bodies.circles[threadId.x] = circle;
}

struct Circle {
    float2 position;
    float radius;
    uint color;
}