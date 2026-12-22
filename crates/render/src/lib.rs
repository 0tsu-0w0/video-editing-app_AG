pub mod ai_vision;
pub mod color;
pub mod color_grading;
pub mod finishing_render;
pub mod generative_render;
pub mod gpu_v100;
pub mod gpu_v110;
pub mod gpu_v30;
pub mod gpu_v70;
pub mod graph;
pub mod hot_shader;
pub mod mask_tracker;
pub mod mesh3d_render;
pub mod node_eval;
pub mod pipeline;
pub mod psd_sprite;
pub mod rig_render;
pub mod sprite;
pub mod text;
pub mod v09_fx;
pub mod v100_render;
pub mod v120_render;
pub mod v130_render;
pub mod v140_render;
pub mod v150_render;
pub mod v160_render;
pub mod v170_render;
pub mod v180_render;
pub mod v190_render;
pub mod v200_render;
pub mod v210_render;
pub mod v220_render;
pub mod v230_render;
pub mod v240_render;
pub mod v250_render;
pub mod v260_render;
pub mod v270_render;
pub mod v280_render;
pub mod v290_render;
pub mod v300_render;
pub mod v60_render;
pub mod v80_render;
pub mod v90_render;
pub mod vfx_track;

pub use ai_vision::{
    AutoReframeConfig, LocalVisionBackend, LocalVisionStatus, MotionVector, OpticalFlowConfig,
    ReframeSample, SegmentationConfig, SuperResolutionConfig, analyze_scene_auto_reframe,
    apply_ai_segmentation, apply_ai_super_res_detail, build_auto_reframe_commands,
    detect_local_vision_status, detect_subject_focus_in_frame, estimate_optical_flow,
    interpolate_frame_optical_flow, smooth_reframe_trajectory, upscale_super_resolution,
};
pub use color::{LinearImage, LinearPremul, linear_to_srgb, srgb_to_linear};
pub use color_grading::{
    BUILTIN_LUT_PRESETS, CubeLut3D, HIST_BINS, PARADE_BINS, PARADE_COLS, VECTORSCOPE_SIZE,
    VideoScopeData, WAVEFORM_BINS, WAVEFORM_COLS, apply_hsl_qualifier_rgb, apply_scene_color_grade,
    apply_scene_color_management, compute_auto_color_match, compute_video_scopes,
    emit_sample_cube_luts, evaluate_tone_curve_lut,
};
pub use finishing_render::apply_cinema_finishing;
pub use generative_render::{
    encode_linear_image_png_bytes, measure_scene_video_qc_metrics, render_generative_bg,
    score_frame_thumbnail_attractiveness, select_best_thumbnail_frame,
};
pub use gpu_v30::{
    COLOR_GRADE_COMPUTE_WGSL, GpuBenchmarkReport, GpuV30Capabilities, GpuV30Pipeline,
    VIDEO_SCOPES_COMPUTE_WGSL, benchmark_v30_gpu_pipeline, detect_gpu_v30_capabilities,
    run_gpu_or_cpu_grade_and_scopes,
};
pub use gpu_v70::{
    FAST_ACES_COLOR_MGMT_WGSL, FAST_BLEND_MASK_WGSL, FastBlendMaskParams, FastMaskShape,
    FramePoolBenchmarkReport, FramePoolBucketKey, FramePoolMetrics, GpuV70FastPipeline,
    GpuV70Status, PoolSurfaceFormat, ResidentFramePool, benchmark_v70_frame_pool,
    compose_ab_split_linear, detect_gpu_v70_status, execute_fast_blend_mask_cpu,
    execute_v70_aces_or_cpu, execute_v70_blend_mask_or_cpu, render_ab_compare_scene,
};
pub use gpu_v100::{
    FLUID_2D_ADVECTION_WGSL, GpuV100BenchmarkReport, GpuV100ComputePipeline,
    SPATIAL_360_EQUIRECT_WGSL, WgslValidationSummary, benchmark_v100_gpu_or_cpu,
    execute_v100_spatial_360_or_cpu, validate_all_builtin_wgsl_shaders,
};
pub use gpu_v110::{
    GpuZeroCopyExecutionStats, GpuZeroCopyRenderGraph, ZERO_COPY_COMPOSITE_GRADE_WGSL,
    benchmark_v110_zero_copy_graph, draw_profiler_hud_overlay,
    execute_zero_copy_chain_cpu_reference, execute_zero_copy_gpu_graph_or_cpu,
};
pub use graph::{EFFECTS_WGSL_SOURCE, RenderGraph, render_frame_batch_parallel};
pub use hot_shader::{
    HotShaderEntry, ShaderHotReloader, ShaderReloadStatus, register_shader_dir, validate_wgsl,
};
pub use mask_tracker::{apply_bezier_masks, track_point_across_frames, track_point_in_scene};
pub use mesh3d_render::{
    CameraTrack3DSample, analyze_3d_camera_track, build_3d_camera_track_command,
    render_mesh_data_pbr, render_mesh_data_pbr_with_adv, render_mesh3d_item,
    render_mesh3d_item_with_adv,
};
pub use node_eval::{LayerRenderPacket, evaluate_node_composite_graph};
pub use pipeline::{
    COMPOSITE_COMPUTE_WGSL_SOURCE, GpuEffectUniform, GpuPostProcessPass, HeadlessGpuOffloader,
    WgpuComputeCompositor, WgpuPreviewPipeline,
};
pub use psd_sprite::PsdCharacterAsset;
pub use rig_render::{
    compute_frame_histogram_chi_sq, detect_scene_cuts_in_scene, render_rigged_puppet,
};
pub use sprite::{load_png_linear, render_placeholder_character, scale_linear_image};
pub use text::{StyledSpan, TextRenderer, parse_inline_text_spans, strip_inline_tags};
pub use v09_fx::{
    apply_3d_lighting_tint, build_drop_shadow_image, render_particle_emitter, render_vector_shape,
};
pub use v60_render::{apply_vfx_paint, render_data_chart};
pub use v80_render::{
    apply_cinema_optical_vfx, apply_warp_and_displacement, compute_sobel_edge_magnitude,
    draw_adr_countdown_streamer, estimate_homography_ransac, project_homography,
    propagate_roto_brush_in_scene, render_svg_morph, render_text_on_path,
    snap_roto_vertices_to_edges, solve_quad_to_quad_homography, track_planar_quad_in_scene,
};
pub use v90_render::{draw_live_tally_hud, render_live_stinger_transition, render_vtuber_avatar};
pub use v100_render::{
    render_cloth_sim_item, render_fluid_sim_item, render_spatial_360_and_stereo_pass,
};
pub use v120_render::{
    HDR_COLOR_WARPER_WGSL, HdrNitWaveformScope, apply_hdr_mastering_pass, apply_pro_colorist_pass,
    compute_hdr_nit_waveform, render_vector_shape_with_repeater, render_vertical_ruby_text,
};
pub use v130_render::{
    VOLUMETRIC_RELIGHT_V130_WGSL, apply_photo_relight_pass, apply_relight_3d_node,
    apply_visual_shader_graph_pass, apply_volumetric_vfx_pass,
    compile_and_validate_visual_shader_graph, render_exr_channel_image,
    render_skinned_character_3d, render_voronoi_fracture_item,
};
pub use v140_render::{
    ACCESSIBILITY_CVD_V140_WGSL, apply_cvd_simulation_pass, compute_image_psnr_db,
    compute_image_ssim, compute_mean_luminance, compute_sobel_edge_change_ratio,
    evaluate_visual_diff, run_enterprise_regression_suite,
};
pub use v150_render::{
    GPU_SURFACE_PRESENT_V150_WGSL, apply_gpu_surface_present_cpu, benchmark_gpu_surface_present,
    generate_filmstrip_thumbnails_parallel, render_gaussian_splat_3d_item,
};
pub use v160_render::{
    RAW_DEBAYER_V160_WGSL, apply_camera_raw_develop_pass, apply_deep_compositing_pass,
    apply_inpaint_and_roto_matte_2_pass, apply_slam_ar_occlusion_pass,
    develop_raw_bayer_frame_to_linear,
};
pub use v170_render::{
    BROADCAST_YUV_PACK_V170_WGSL, apply_broadcast_bus_monitor_pass,
    apply_color_panel_surface_hud_pass, apply_live_multilingual_caption_burnin_pass,
    apply_p2p_mesh_peer_cursor_overlay_pass, pack_linear_frame_to_st2110_uyvy422,
    unpack_st2110_uyvy422_to_linear,
};
pub use v180_render::{
    DCP_XYZ_D65_12BIT_V180_WGSL, apply_autonomous_director_hud_pass, apply_dcp_imf_mastering_pass,
    apply_pq_archive_seal_hud_pass, apply_procedural_world_background_pass,
    decode_dcp_xyz12_to_linear_image, encode_linear_image_to_dcp_xyz12,
};
pub use v190_render::{
    OPTICAL_FLOW_WARP_V190_WGSL, apply_icvfx_led_wall_pass, apply_optical_flow_v2_pass,
    apply_procedural_foley_hud_pass, apply_zk_provenance_badge_pass,
};
pub use v200_render::{
    INTRINSIC_RELIGHT_V200_WGSL, apply_acoustic_ray_hud_pass, apply_neural_relight_pass,
    apply_qa_autopilot_hud_pass, apply_volumetric_4dgs_pass,
};
pub use v210_render::{
    AR_LIVE_STUDIO_V210_WGSL, apply_ar_live_studio_pass, apply_lan_fabric_hud_pass,
    apply_pro_qc_scopes_hud_pass, apply_stage_dmx_ltc_hud_pass,
};
pub use v220_render::{
    STUDIO_OS_DIAGNOSTIC_V220_WGSL, apply_openusd_stage_wireframe_pass,
    apply_series_bible_hud_pass, apply_studio_os_health_console_hud_pass,
    apply_vepatch_merge_hud_pass,
};
pub use v230_render::{
    SPATIAL_STEREO_V230_WGSL, apply_aces20_ocio_drt_pass, apply_film_print_lab_pass,
    apply_music_stem_mixer_hud_pass, apply_spatial_video_stereo_pass,
};
pub use v240_render::{
    MULTIVIEW_WALL_V240_WGSL, apply_alembic_fbx_wireframe_pass, apply_broadcast_subtitle_hud_pass,
    apply_multiview_wall_pass, apply_typography_physics_pass,
};
pub use v250_render::{
    COLORCHECKER_CCM_V250_WGSL, apply_colorchecker_ccm_pass, apply_control_surface_v3_hud_pass,
    apply_multi_region_localize_hud_pass, apply_rolling_shutter_breathing_pass,
};
pub use v260_render::{
    PLAYOUT_SCTE35_V260_WGSL, apply_ltfs_vault_hud_pass, apply_playout_scte35_pass,
    apply_studio_os_v26_certified_hud_pass, apply_wgsl_bench_hud_pass,
};
pub use v270_render::{
    LENS_DISTORTION_V270_WGSL, apply_auto_lipsync_viseme_hud_pass,
    apply_interactive_chapter_hud_pass, apply_lens_distortion_v270_pass,
    apply_mastering_dynamics_hud_pass,
};
pub use v280_render::{
    TEMPORAL_DENOISE_V280_WGSL, apply_camera_projection_v280_pass, apply_speech_enhancer_hud_pass,
    apply_supplemental_imf_hud_pass, apply_temporal_denoise_v280_pass,
};
pub use v290_render::{
    PRO_CHROMA_KEYER_V290_WGSL, apply_daw_interchange_hud_pass, apply_pro_chroma_keyer_v290_pass,
    apply_shot_continuity_hud_pass, apply_webrtc_review_hud_pass,
};
pub use v300_render::{
    HDR_DELTAE2000_V300_WGSL, apply_apex_certification_hud_pass, apply_branch_timeline_hud_pass,
    apply_hdr_calibration_v300_pass, apply_zero_regression_hud_pass,
};
pub use ve_core::{VisualDiffCriteria, VisualDiffVerifyReport};
pub use vfx_track::{
    CameraMotionSample, StabilizeConfig, analyze_camera_shake, apply_corner_pin,
    build_stabilize_commands, compute_shake_compensation, estimate_global_frame_motion, invert_3x3,
    solve_unit_square_to_quad_homography,
};
