#pragma once

#include <mln/style/layers/custom_layer.hpp>
#include <mln/style/layers/custom_layer_host.hpp>
#include <mln/style/layers/custom_layer_render_parameters.hpp>

#include <cstddef>
#include <memory>

namespace mln::bridge {

// The Rust side mirrors CustomLayerRenderParameters as a #[repr(C)] struct
// (`maplibre_native::CustomLayerRenderParameters`); keep the two in lockstep.
static_assert(sizeof(::mln::style::CustomLayerRenderParameters) == 496);
static_assert(offsetof(::mln::style::CustomLayerRenderParameters, projectionMatrix) == 64);
static_assert(offsetof(::mln::style::CustomLayerRenderParameters, globe) == 320);
static_assert(offsetof(::mln::style::CustomLayerRenderParameters, projectionTransition) == 328);
static_assert(offsetof(::mln::style::CustomLayerRenderParameters, globeClippingPlane) == 464);

using CustomLayerRenderFn = void (*)(void* user, const ::mln::style::CustomLayerRenderParameters* params);
using CustomLayerDropFn = void (*)(void* user);

// A custom layer whose render() calls back into Rust with the frame's parameters. It records no
// draws: it's for hosts that render elsewhere and need the map's camera in step with the map.
class CallbackLayerHost final : public ::mln::style::CustomLayerHost {
public:
    CallbackLayerHost(CustomLayerRenderFn render_, CustomLayerDropFn drop_, void* user_)
        : renderFn(render_),
          dropFn(drop_),
          user(user_) {}
    ~CallbackLayerHost() override { dropFn(user); }

    void initialize(const ::mln::style::CustomLayerInitParameters&) override {}
    void render(const ::mln::style::CustomLayerRenderParameters& params) override { renderFn(user, &params); }
    void contextLost() override {}
    void deinitialize() override {}

private:
    CustomLayerRenderFn renderFn;
    CustomLayerDropFn dropFn;
    void* user;
};

} // namespace mln::bridge
