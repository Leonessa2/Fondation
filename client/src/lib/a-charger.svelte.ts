// D1432 (B-ENT3) : les objets choisis à l'Entrepôt pour une flotte. Le Quai les retrouve cochés dès qu'un véhicule est
// choisi, puis oublie la liste.
export const aCharger = $state<{ objets: string[] }>({ objets: [] });
