import type { PropsWithChildren } from "react";
import { NavLink } from "react-router-dom";

export function Layout({ children }: PropsWithChildren) {
  return (
    <div className="layout">
      <header className="topbar">
        <div className="brand">
          <span className="dot" />
          Streaming Home
        </div>
        <nav className="nav">
          <NavLink to="/" end>
            Vídeos
          </NavLink>
          <NavLink to="/settings">Configurações</NavLink>
        </nav>
      </header>
      <main className="main">{children}</main>
    </div>
  );
}
