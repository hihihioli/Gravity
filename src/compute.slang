struct Scene {
    ConstantBuffer<Uniforms> uniforms;
}

struct Bodies {
    RWStructuredBuffer<float> masses;
    RWStructuredBuffer<float2> velocities;
    RWStructuredBuffer<float2> accelerations;
    RWStructuredBuffer<float4> colors;
    RWStructuredBuffer<float> radii;
    RWStructuredBuffer<Circle> circles;
    RWStructuredBuffer<float2> positions;
}

struct Uniforms {
    uint frame_count;
    float dt;
    uint num_bodies;
    float epsilon_squared;
}

ParameterBlock<Scene> scene;
ParameterBlock<Bodies> bodies;

[shader("compute")]
[numthreads(128)]
void update_position(uint3 threadId: SV_DispatchThreadID) {
    if (threadId.x >= scene.uniforms.num_bodies) {
        return;
    }

     Circle circle = bodies.circles[threadId.x];
     circle.old_position = bodies.positions[threadId.x];
     bodies.circles[threadId.x] = circle;

     bodies.positions[threadId.x] +=
        bodies.velocities[threadId.x] * scene.uniforms.dt +
        0.5 * bodies.accelerations[threadId.x] * scene.uniforms.dt * scene.uniforms.dt;
}


[shader("compute")]
[numthreads(128)]
void update_acceleration(uint3 threadId: SV_DispatchThreadID) {
    if (threadId.x >= scene.uniforms.num_bodies) {
        return;
    }

    //New positions have already been calculated
    float2 my_position = bodies.positions[threadId.x];

    //Get new accelerations
    float2 acceleration_sum = 0;
    for (int i = 0; i < scene.uniforms.num_bodies; i++) {
        float2 difference = bodies.positions[i] - my_position;
        float inv_dist = rsqrt(dot(difference,difference)+scene.uniforms.epsilon_squared);
        acceleration_sum += bodies.masses[i] * difference * inv_dist * inv_dist * inv_dist;
    }


    //Calculate new velocities
    bodies.velocities[threadId.x] = bodies.velocities[threadId.x] +
    (bodies.accelerations[threadId.x] + acceleration_sum)/2 * scene.uniforms.dt;

    bodies.accelerations[threadId.x] = acceleration_sum;


    Circle circle = bodies.circles[threadId.x];
    circle.color = packUnorm4x8(bodies.colors[threadId.x]);
    circle.radius = bodies.radii[threadId.x];
    circle.position = my_position;

    bodies.circles[threadId.x] = circle;
}

struct Circle {
    float2 position;
    float2 old_position;
    float radius;
    uint color;
}

