use tokio_postgres::{Error, NoTls, types::Type};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let (client, connection) =
        tokio_postgres::connect("host=localhost user=deptool password=deptool", NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });

    let create_relases = client.prepare(
            "CREATE TABLE Releases (Id int PRIMARY KEY, Version varchar(255) NOT NULL, Date varchar(255) NOT NULL, Body varchar(255))").await?;

    match client.query(&create_relases, &[]).await {
        Ok(v) => println!("Got res {:?}", v),
        Err(e) => println!("Got err {}", e.as_db_error().unwrap()),
    };

    let rows = match client.prepare("SELECT * FROM Releases").await {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    let rows_insert = match client
        .prepare(
            format!(
                "INSERT INTO Releases VALUES ({}, {}, {}, {})",
                1, "v0.0.1", "12-04-2021", "Test",
            )
            .as_str(),
        )
        .await
    {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    let params = [
        ("1", Type::TEXT),
        ("v0.0.1", Type::TEXT),
        ("12-04-2021", Type::TEXT),
        ("Test", Type::TEXT),
    ];

    //let insert =
    //            "INSERT INTO Releases VALUES ({}, {}, {}, {})",
    //            1, "v0.0.1", "12-04-2021", "Test";

    let res = client
        .query(
            "INSERT INTO Release ($1::TEXT, $2::TEXT, $3::TEXT, $4::TEXT)",
            &[&"1", &"v0.0.1", &"12-04-2021", &"test"],
        )
        .await?;

    println!("{:?}", res);

    Ok(())
}
