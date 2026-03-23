use tokio_postgres::{Error, NoTls};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let (client, connection) =
        tokio_postgres::connect("host=localhost user=deptool password=deptool", NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });

    let create_query = "CREATE TABLE IF NOT EXISTS releases (
      id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
      version TEXT NOT NULL,
      date TEXT NOT NULL,
      body TEXT NOT NULL
  )";
    client.batch_execute(create_query).await?;

    let params: &[&(dyn tokio_postgres::types::ToSql + Sync)] =
        &[&"v2.0.0", &"02-01-2024", &"Test body 2"];
    let insert_statement = client
        .prepare("INSERT INTO Releases (version, date, body) VALUES($1, $2, $3)")
        .await?;
    //client.query(&insert_statement, params).await?;

    let query_res = client.query("SELECT * FROM Releases", &[]).await?;
    for row in query_res {
        let id: i64 = row.get("id");
        let version: String = row.get("version");
        let date: String = row.get("date");
        let body: String = row.get("body");

        println!("id={id} | version={version} | date={date} | body={body}");
    }

    Ok(())
}
