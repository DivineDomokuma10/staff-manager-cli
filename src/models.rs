pub enum Department {
    Finance,
    Marketing,
    Operations,
    Engineering,
    HumanResources,
}

pub enum EmploymentStatus {
    Active,
    OnLeave,
    Terminated,
}

pub struct Employee {
    id: u32,
    age: u8,
    job_title: String,
    full_name: String,
    department: Department,
    status: EmploymentStatus,
}
