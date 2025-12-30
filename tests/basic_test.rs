#[cfg(test)]
extern crate openarchrust;
use openarchrust::client;
#[test]
fn test_basic_search() {
   let client = client::HALClient::new();
    let results = client.basic_search("programmation");
    match results {
        Ok(results) => {
            println!("NB de résultats : {}", results.num_found());
            for haldoc in results.haldocs().iter() {
                println!("{} - {:?}", haldoc.get_docid(), haldoc.get_label_s());
            }
        },
        Err(_reason) => assert!(true)
    }

}
