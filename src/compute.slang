static const int threads = 128;

struct Scene {
    ConstantBuffer<Uniforms> uniforms;
}

struct Bodies {
    RWStructuredBuffer<float> masses;
    RWStructuredBuffer<float2> velocities;
    RWStructuredBuffer<float2> accelerations;
    RWStructuredBuffer<float4> colors;
    RWStructuredBuffer<float> radii;
    RWStructuredBuffer<float2> old_positions;
    RWStructuredBuffer<float2> positions;
}

struct Uniforms {
    float2 center_mass;
    uint frame_count;
    float dt;
    uint num_bodies;
    float epsilon_squared;
}

ParameterBlock<Scene> scene;
ParameterBlock<Bodies> bodies;

[shader("compute")]
[numthreads(threads)]
void update_position(uint3 threadId: SV_DispatchThreadID) {
    if (threadId.x >= scene.uniforms.num_bodies) {
        return;
    }

     bodies.old_positions[threadId.x] = bodies.positions[threadId.x];

     bodies.positions[threadId.x] +=
        bodies.velocities[threadId.x] * scene.uniforms.dt +
        0.5 * bodies.accelerations[threadId.x] * scene.uniforms.dt * scene.uniforms.dt;
}

[shader("compute")]
[numthreads(threads)]
void init_velocity(uint3 threadId: SV_DispatchThreadID) {
    if (threadId.x >= scene.uniforms.num_bodies) {
        return;
    }
    let position = bodies.positions[threadId.x];
    let acceleration = bodies.accelerations[threadId.x];

    let diff = scene.uniforms.center_mass - position;
    let r = length(diff);
    let diff_unit = (diff)/r;
    let a_radial = dot(acceleration,diff_unit);
    let velocity = sqrt(max(a_radial*r,0));

    bodies.velocities[threadId.x] = float2(diff_unit.y,-diff_unit.x) * velocity;
}


[shader("compute")]
[numthreads(threads)]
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
}
