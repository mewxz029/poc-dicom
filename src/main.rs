use dicom::dictionary_std::tags;
use dicom::object::open_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let obj = open_file("src/0001.dcm")?;

    let patient_id = obj.element(tags::PATIENT_ID)?.to_str()?;
    let patient_name = obj.element(tags::PATIENT_NAME)?.to_str()?;
    let modality = obj.element(tags::MODALITY)?.to_str()?;

    println!("Patient ID: {}", patient_id);
    println!("Patient Name: {}", patient_name);
    println!("Modality: {}", modality);

    Ok(())
}
