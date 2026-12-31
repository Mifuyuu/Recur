import { useState } from "recur";
import { Pagination } from "recur/ui";

export default function App() {
  const [page, setPage] = useState(3);
  return <Pagination page={page} pages={12} onChange={setPage} />;
}
