#![allow(non_snake_case, clippy::pub_underscore_fields)]

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoesDataset {
    pub dimensions: Dimensions,
    pub variables: Variables,
    pub attributes: GlobalAttributes,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimensions {
    pub y: usize,
    pub x: usize,
    pub number_of_time_bounds: usize,
    pub band: usize,
    pub number_of_image_bounds: usize,
    pub number_of_harmonization_coefficients: usize,
    pub num_star_looks: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalAttributes {
    pub naming_authority: String,
    pub Conventions: String,
    pub standard_name_vocabulary: String,
    pub institution: String,
    pub project: String,
    pub production_site: String,
    pub production_environment: String,
    pub spatial_resolution: String,
    pub Metadata_Conventions: String,
    pub orbital_slot: String,
    pub platform_ID: String,
    pub instrument_type: String,
    pub scene_id: String,
    pub instrument_ID: String,
    pub title: String,
    pub summary: String,
    pub keywords: String,
    pub keywords_vocabulary: String,
    pub iso_series_metadata_id: String,
    pub license: String,
    pub processing_level: String,
    pub cdm_data_type: String,
    pub dataset_name: String,
    pub production_data_source: String,
    pub timeline_id: String,
    pub date_created: String,
    pub time_coverage_start: String,
    pub time_coverage_end: String,
    pub LUT_Filenames: String,
    #[serde(rename = "id")]
    pub id_field: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variables {
    pub Rad: RadVar,
    pub DQF: DQFVar,
    pub t: TVar,
    pub y: YVar,
    pub x: XVar,
    pub time_bounds: TimeBoundsVar,
    pub goes_imager_projection: GoesImagerProjectionVar,
    pub y_image: YImageVar,
    pub y_image_bounds: YImageBoundsVar,
    pub x_image: XImageVar,
    pub x_image_bounds: XImageBoundsVar,
    pub nominal_satellite_subpoint_lat: NominalSatelliteSubpointLatVar,
    pub nominal_satellite_subpoint_lon: NominalSatelliteSubpointLonVar,
    pub nominal_satellite_height: NominalSatelliteHeightVar,
    pub geospatial_lat_lon_extent: GeospatialLatLonExtentVar,
    pub yaw_flip_flag: YawFlipFlagVar,
    pub band_id: BandIdVar,
    pub band_wavelength: BandWavelengthVar,
    pub esun: EsunVar,
    pub kappa0: Kappa0Var,
    pub planck_fk1: PlanckFk1Var,
    pub planck_fk2: PlanckFk2Var,
    pub planck_bc1: PlanckBc1Var,
    pub planck_bc2: PlanckBc2Var,
    pub a_h_NRTH: AHNRTHVar,
    pub b_h_NRTH: BHNRTHVar,
    pub valid_pixel_count: ValidPixelCountVar,
    pub missing_pixel_count: MissingPixelCountVar,
    pub saturated_pixel_count: SaturatedPixelCountVar,
    pub undersaturated_pixel_count: UndersaturatedPixelCountVar,
    pub focal_plane_temperature_threshold_exceeded_count:
        FocalPlaneTemperatureThresholdExceededCountVar,
    pub min_radiance_value_of_valid_pixels: MinRadianceValueOfValidPixelsVar,
    pub max_radiance_value_of_valid_pixels: MaxRadianceValueOfValidPixelsVar,
    pub mean_radiance_value_of_valid_pixels: MeanRadianceValueOfValidPixelsVar,
    pub std_dev_radiance_value_of_valid_pixels: StdDevRadianceValueOfValidPixelsVar,
    pub maximum_focal_plane_temperature: MaximumFocalPlaneTemperatureVar,
    pub focal_plane_temperature_threshold_increasing: FocalPlaneTemperatureThresholdIncreasingVar,
    pub focal_plane_temperature_threshold_decreasing: FocalPlaneTemperatureThresholdDecreasingVar,
    pub percent_uncorrectable_L0_errors: PercentUncorrectableL0ErrorsVar,
    pub earth_sun_distance_anomaly_in_AU: EarthSunDistanceAnomalyInAUVar,
    pub algorithm_dynamic_input_data_container: AlgorithmDynamicInputDataContainerVar,
    pub processing_parm_version_container: ProcessingParmVersionContainerVar,
    pub algorithm_product_version_container: AlgorithmProductVersionContainerVar,
    pub t_star_look: TStarLookVar,
    pub band_wavelength_star_look: BandWavelengthStarLookVar,
    pub star_id: StarIdVar,
    pub channel_integration_time: ChannelIntegrationTimeVar,
    pub channel_gain_field: ChannelGainFieldVar,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RadVar {
    pub data: Vec<i16>,
    pub _FillValue: i16,
    pub long_name: String,
    pub standard_name: String,
    pub _Unsigned: String,
    pub sensor_band_bit_depth: i8,
    pub valid_range: Vec<f32>,
    pub scale_factor: f32,
    pub add_offset: f32,
    pub units: String,
    pub resolution: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
    pub ancillary_variables: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DQFVar {
    pub data: Vec<i8>,
    pub _FillValue: i8,
    pub long_name: String,
    pub standard_name: String,
    pub _Unsigned: String,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
    pub flag_values: Vec<f32>,
    pub flag_meanings: String,
    pub number_of_qf_values: i8,
    pub percent_good_pixel_qf: f32,
    pub percent_conditionally_usable_pixel_qf: f32,
    pub percent_out_of_range_pixel_qf: f32,
    pub percent_no_value_pixel_qf: f32,
    pub percent_focal_plane_temperature_threshold_exceeded_qf: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TVar {
    pub data: f64,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
    pub axis: String,
    pub bounds: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YVar {
    pub data: Vec<i16>,
    pub scale_factor: f32,
    pub add_offset: f32,
    pub units: String,
    pub axis: String,
    pub long_name: String,
    pub standard_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XVar {
    pub data: Vec<i16>,
    pub scale_factor: f32,
    pub add_offset: f32,
    pub units: String,
    pub axis: String,
    pub long_name: String,
    pub standard_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeBoundsVar {
    pub data: Vec<f64>,
    pub long_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoesImagerProjectionVar {
    pub data: i32,
    pub long_name: String,
    pub grid_mapping_name: String,
    pub perspective_point_height: f64,
    pub semi_major_axis: f64,
    pub semi_minor_axis: f64,
    pub inverse_flattening: f64,
    pub latitude_of_projection_origin: f64,
    pub longitude_of_projection_origin: f64,
    pub sweep_angle_axis: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YImageVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
    pub axis: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YImageBoundsVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XImageVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
    pub axis: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XImageBoundsVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NominalSatelliteSubpointLatVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NominalSatelliteSubpointLonVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NominalSatelliteHeightVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeospatialLatLonExtentVar {
    pub data: f32,
    pub long_name: String,
    pub geospatial_westbound_longitude: f32,
    pub geospatial_northbound_latitude: f32,
    pub geospatial_eastbound_longitude: f32,
    pub geospatial_southbound_latitude: f32,
    pub geospatial_lat_center: f32,
    pub geospatial_lon_center: f32,
    pub geospatial_lat_nadir: f32,
    pub geospatial_lon_nadir: f32,
    pub geospatial_lat_units: String,
    pub geospatial_lon_units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YawFlipFlagVar {
    pub data: i8,
    pub long_name: String,
    pub _Unsigned: String,
    pub _FillValue: i8,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub flag_values: Vec<f32>,
    pub flag_meanings: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BandIdVar {
    pub data: Vec<i8>,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BandWavelengthVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EsunVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kappa0Var {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanckFk1Var {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanckFk2Var {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanckBc1Var {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanckBc2Var {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AHNRTHVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BHNRTHVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidPixelCountVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissingPixelCountVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaturatedPixelCountVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndersaturatedPixelCountVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocalPlaneTemperatureThresholdExceededCountVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinRadianceValueOfValidPixelsVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaxRadianceValueOfValidPixelsVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeanRadianceValueOfValidPixelsVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StdDevRadianceValueOfValidPixelsVar {
    pub data: f32,
    pub long_name: String,
    pub standard_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaximumFocalPlaneTemperatureVar {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocalPlaneTemperatureThresholdIncreasingVar {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocalPlaneTemperatureThresholdDecreasingVar {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PercentUncorrectableL0ErrorsVar {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub valid_range: Vec<f32>,
    pub units: String,
    pub coordinates: String,
    pub grid_mapping: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthSunDistanceAnomalyInAUVar {
    pub data: f32,
    pub long_name: String,
    pub _FillValue: f32,
    pub units: String,
    pub coordinates: String,
    pub cell_methods: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlgorithmDynamicInputDataContainerVar {
    pub data: i32,
    pub long_name: String,
    pub input_ABI_L0_data: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessingParmVersionContainerVar {
    pub data: i32,
    pub long_name: String,
    pub L1b_processing_parm_version: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlgorithmProductVersionContainerVar {
    pub data: i32,
    pub long_name: String,
    pub algorithm_version: String,
    pub product_version: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TStarLookVar {
    pub data: Vec<f64>,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
    pub axis: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BandWavelengthStarLookVar {
    pub data: Vec<f32>,
    pub long_name: String,
    pub standard_name: String,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarIdVar {
    pub data: Vec<i16>,
    pub long_name: String,
    pub _Unsigned: String,
    pub _FillValue: i16,
    pub coordinates: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelIntegrationTimeVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelGainFieldVar {
    pub data: i32,
    pub long_name: String,
    pub _FillValue: i32,
    pub units: String,
}

fn main() {
    let dataset = {
        let file = netcdf::open("data.nc").unwrap();

        netcdf_serde::from_file::<GoesDataset>(&file).unwrap()
    };

    println!("Size: ({}, {})", dataset.dimensions.x, dataset.dimensions.y);
}
