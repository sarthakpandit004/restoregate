export default function Home() {
  return (
    <main className="page">
      <h1>RestoreGate</h1>
      <p>
        This Next.js app is optional. The judge path is the Rust crate.
      </p>
      <pre className="snippet">{`cargo test --workspace
cargo run -p restoregate -- demo`}</pre>
      <p>
        After persistent expiry, the naive withdraw test still passes on the
        test host. RestoreGate fails that archived share entry. A later{" "}
        <span className="mono">get_ttl</span> read restores the entry and hides
        the archive.
      </p>
      <p>
        Testnet vault-buggy:{" "}
        <span className="mono">
          CB5K4TIQTRA6TCC2HQUS4AZICNPEGODCMUZTRJFSUBBW2MAJWSHSE3T7
        </span>
      </p>
      <p>
        Testnet vault-fixed:{" "}
        <span className="mono">
          CA2JZMIOD5EBYSOZ6INKOYIJFGTNB2IBWRAIC2R23ZSCXNIKHV2RB7C3
        </span>
      </p>
      <p>
        Local tests use the SDK stand-in address{" "}
        <span className="mono">
          CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM
        </span>
        . That is not a deployed contract. Persistent expiry is local: testnet{" "}
        <span className="mono">min_persistent_ttl</span> is 120960 ledgers.
      </p>
    </main>
  );
}
