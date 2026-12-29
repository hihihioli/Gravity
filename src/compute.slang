static const int TILE_SIZE = 512;

groupshared float3 sharedTile[TILE_SIZE];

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
[numthreads(TILE_SIZE)]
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
[numthreads(TILE_SIZE)]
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

    Random random = Random(threadId.x);

    bodies.velocities[threadId.x] = float2(diff_unit.y,-diff_unit.x) * velocity * (2*(random.random()-0.5) * 0.04 + 1);
}


[shader("compute")]
[numthreads(TILE_SIZE)]
void update_acceleration(uint3 globalThreadId: SV_DispatchThreadID, uint3 localThreadId: SV_GroupThreadID) {
    int body_count = scene.uniforms.num_bodies;
    //save my position
    float2 my_position = (globalThreadId.x < body_count) ? bodies.positions[globalThreadId.x] : float2(0);

    float2 acceleration_sum = 0;

    int num_tiles = (body_count + TILE_SIZE - 1) / TILE_SIZE; //Ceiling division for total tiles needed
    //go through each tile as a workgroup
    for (int tile = 0; tile < num_tiles; tile++) {
        int loadId = tile * TILE_SIZE + localThreadId.x; //which index to load for the group

        if (loadId < body_count) {
            // load the piece into the tile
            sharedTile[localThreadId.x] = float3(bodies.positions[loadId],bodies.masses[loadId]);
        } else {
            // we are out of bounds so make up some data
            sharedTile[localThreadId.x] = float3(0);
        }

        GroupMemoryBarrierWithGroupSync(); // wait until even the slow threads finish their part

        //loop through this section of data
        if (globalThreadId.x < body_count) {
            // since the mass of out of bounds particles is 0, we can use them
            for (int i = 0; i < TILE_SIZE; i++) {
                //get the goods
                float3 other = sharedTile[i];
                //do the calc
                accelCalc(acceleration_sum, my_position, other.xy, other.z);
            }
        }

        GroupMemoryBarrierWithGroupSync();
    }

    if (globalThreadId.x >= body_count) {
        return;
    }
    //Calculate new velocities
    bodies.velocities[globalThreadId.x] = bodies.velocities[globalThreadId.x] +
    (bodies.accelerations[globalThreadId.x] + acceleration_sum)/2 * scene.uniforms.dt;

    bodies.accelerations[globalThreadId.x] = acceleration_sum;
}

void accelCalc(inout float2 accel_sum, float2 apos, float2 bpos, float bmass) {
    float2 difference = bpos - apos;
    float inv_dist = rsqrt(dot(difference,difference)+scene.uniforms.epsilon_squared);
    accel_sum += bmass * difference * inv_dist * inv_dist * inv_dist;
}


struct Random {
    uint state;

    [mutating] float random() {
        this.state = (this.state * uint(747796405)) + uint(2891336453);
        uint result = ((this.state >> ((this.state >> 28) + 4)) ^ this.state) * 277803737;
        result = (result >> 22) ^ result;

        return float(result)/(4294967296.0); // 32 bit integer total possible values
    }
}