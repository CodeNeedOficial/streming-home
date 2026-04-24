import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import type { Library } from "../types";

export function Settings() {
  const [libraries, setLibraries] = useState<Library[]>([]);
  const [newPath, setNewPath] = useState("/media");
  const [error, setError] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const data = await api.listLibraries();
      setLibraries(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : "failed to load libraries");
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setInfo(null);
    setBusy(true);
    try {
      await api.createLibrary(newPath.trim());
      setNewPath("/media");
      setInfo("Biblioteca cadastrada. Não esqueça de executar um scan.");
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "failed to create library");
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (id: string) => {
    if (!confirm("Remover esta biblioteca? Os vídeos indexados a partir dela serão apagados do catálogo.")) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await api.deleteLibrary(id);
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "failed to delete library");
    } finally {
      setBusy(false);
    }
  };

  const handleScan = async () => {
    setBusy(true);
    setError(null);
    setInfo(null);
    try {
      const report = await api.scan();
      setInfo(
        `Scan concluído: ${report.files_added} adicionado(s), ${report.files_updated} atualizado(s), ${report.files_removed} removido(s).`,
      );
    } catch (e) {
      setError(e instanceof Error ? e.message : "scan failed");
    } finally {
      setBusy(false);
    }
  };

  return (
    <section>
      <h1>Configurações</h1>
      <p className="muted">
        Cadastre diretórios locais que contenham vídeos. Dentro do container,
        os arquivos do host ficam disponíveis sob <code>/media</code>. Use um
        caminho sob essa raiz (por exemplo, <code>/media/filmes</code>).
      </p>

      <form className="form-row" onSubmit={handleCreate}>
        <input
          type="text"
          className="input"
          value={newPath}
          onChange={(e) => setNewPath(e.target.value)}
          placeholder="/media/filmes"
          required
        />
        <button type="submit" className="btn" disabled={busy}>
          Cadastrar
        </button>
        <button
          type="button"
          className="btn btn-secondary"
          onClick={handleScan}
          disabled={busy}
        >
          Escanear agora
        </button>
      </form>

      {error && <p className="error">{error}</p>}
      {info && <p className="info">{info}</p>}

      <h2>Bibliotecas cadastradas</h2>
      {libraries.length === 0 ? (
        <p className="muted">Nenhuma biblioteca cadastrada ainda.</p>
      ) : (
        <table className="table">
          <thead>
            <tr>
              <th>Caminho</th>
              <th>Criado em</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {libraries.map((lib) => (
              <tr key={lib.id}>
                <td className="mono">{lib.path}</td>
                <td>{lib.created_at}</td>
                <td>
                  <button
                    type="button"
                    className="btn btn-danger"
                    onClick={() => handleDelete(lib.id)}
                    disabled={busy}
                  >
                    Remover
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
